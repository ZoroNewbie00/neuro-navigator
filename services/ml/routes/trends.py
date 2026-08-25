import os
import joblib
import numpy as np
import pandas as pd
from pathlib import Path
from fastapi import APIRouter, HTTPException
from cassandra.cluster import Cluster
from cassandra.query import ValueSequence
from datetime import datetime, timedelta

router = APIRouter()

MODELS_DIR = Path("/tmp/neuro_models")
MODELS_DIR.mkdir(exist_ok=True)

DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
# mirrors score_to_label() in services/api/src/models/mod.rs
SCORE_LABELS = [(25, "Very Calm"), (45, "Calm"), (65, "Moderate"), (80, "Busy")]


def get_cassandra():
    hosts = os.getenv("CASSANDRA_HOSTS", "cassandra").split(",")
    cluster = Cluster(hosts)
    return cluster.connect("neuronavigator")


def score_label(score: float) -> str:
    for upper, label in SCORE_LABELS:
        if score <= upper:
            return label
    return "Overwhelming"


def train_model(location_id: str):
    session = get_cassandra()
    today = datetime.utcnow().date()
    dates = [today - timedelta(days=i) for i in range(90)]

    rows = session.execute(
        """SELECT sensory_score, reported_at FROM sensory_reports
           WHERE location_id = %s AND report_date IN %s""",
        (location_id, ValueSequence(dates))
    )

    records = [{"score": r.sensory_score, "ts": r.reported_at} for r in rows]
    if len(records) < 15:
        return None

    df = pd.DataFrame(records)
    df["hour"] = pd.to_datetime(df["ts"]).dt.hour
    df["dow"] = pd.to_datetime(df["ts"]).dt.dayofweek

    X = df[["hour", "dow"]].values
    y = df["score"].values

    from sklearn.ensemble import GradientBoostingRegressor
    model = GradientBoostingRegressor(n_estimators=80, max_depth=3, random_state=42)
    model.fit(X, y)

    joblib.dump(model, MODELS_DIR / f"{location_id}.pkl")
    return model


def get_model(location_id: str):
    model_path = MODELS_DIR / f"{location_id}.pkl"
    if model_path.exists():
        return joblib.load(model_path)
    return train_model(location_id)


@router.get("/{location_id}/heatmap")
def get_heatmap(location_id: str):
    model = get_model(location_id)
    if model is None:
        raise HTTPException(status_code=404, detail="not enough data for this location yet")

    grid = []
    min_score, min_day, min_hour = 999, 0, 0

    for day in range(7):
        for hour in range(24):
            score = float(np.clip(model.predict([[hour, day]])[0], 0, 100))
            rounded = round(score, 1)
            grid.append({"day": day, "hour": hour, "score": rounded, "label": score_label(rounded)})
            if rounded < min_score:
                min_score, min_day, min_hour = rounded, day, hour

    return {
        "heatmap": grid,
        "quietest": {
            "day": DAYS[min_day],
            "hour": min_hour,
            "score": min_score,
            "label": score_label(min_score)
        }
    }


@router.get("/by-name/{name}")
def trend_by_name(name: str):
    from pymongo import MongoClient
    mongo = MongoClient(os.getenv("MONGODB_URI", "mongodb://mongodb:27017"))
    db = mongo["neuronavigator"]

    import re
    loc = db.locations.find_one({"name": re.compile(name, re.IGNORECASE)})
    if not loc:
        return f"No location named '{name}' found."

    location_id = str(loc["_id"])
    model = get_model(location_id)
    if not model:
        return f"Not enough trend data for {loc['name']} yet."

    now = datetime.now()
    current_score = float(np.clip(
        model.predict([[now.hour, now.weekday()]])[0], 0, 100
    ))

    # find best 3 windows
    best = []
    for day in range(7):
        for hour in range(6, 22):
            s = float(np.clip(model.predict([[hour, day]])[0], 0, 100))
            best.append((s, day, hour))
    best.sort()
    top3 = best[:3]

    windows = ", ".join([f"{DAYS[d]} at {h}:00" for _, d, h in top3])
    return (
        f"{loc['name']}: predicted score right now is {current_score:.0f}/100 ({score_label(current_score)}). "
        f"Quietest windows this week: {windows}."
    )
