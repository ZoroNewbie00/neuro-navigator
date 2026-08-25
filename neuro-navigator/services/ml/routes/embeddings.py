import os
from fastapi import APIRouter
from qdrant_client import QdrantClient
from qdrant_client.models import VectorParams, Distance, PointStruct, Filter, FieldCondition, Range
from sentence_transformers import SentenceTransformer
from pymongo import MongoClient
from bson import ObjectId

router = APIRouter()

COLLECTION = "locations"
_model = None
_qdrant = None


def get_model():
    global _model
    if _model is None:
        _model = SentenceTransformer("all-MiniLM-L6-v2")
    return _model


def get_qdrant():
    global _qdrant
    if _qdrant is None:
        url = os.getenv("QDRANT_URL", "http://qdrant:6333")
        _qdrant = QdrantClient(url=url)
        # create collection if needed
        collections = [c.name for c in _qdrant.get_collections().collections]
        if COLLECTION not in collections:
            _qdrant.create_collection(
                COLLECTION,
                vectors_config=VectorParams(size=384, distance=Distance.COSINE)
            )
    return _qdrant


def location_to_text(loc: dict) -> str:
    """turn a location doc into something embeddings understand"""
    parts = [loc.get("name", ""), loc.get("category", "")]
    scores = loc.get("live_scores", {})
    if scores.get("sound", 5) <= 2:
        parts.append("quiet peaceful calm")
    if scores.get("lighting", 5) <= 1.5:
        parts.append("natural light bright windows")
    if scores.get("crowd", 5) <= 2:
        parts.append("uncrowded empty spacious")
    attrs = loc.get("attributes", {})
    if attrs.get("outdoor"):
        parts.append("outdoor open air nature")
    if attrs.get("background_music") == "no":
        parts.append("no music silent")
    return " ".join(p for p in parts if p)


@router.post("/sync")
def sync_all():
    """embed all locations from mongo into qdrant"""
    mongo = MongoClient(os.getenv("MONGODB_URI", "mongodb://mongodb:27017"))
    db = mongo["neuronavigator"]
    model = get_model()
    qdrant = get_qdrant()

    locations = list(db.locations.find({}))
    points = []

    for i, loc in enumerate(locations):
        text = location_to_text(loc)
        vector = model.encode(text).tolist()
        [lng, lat] = loc.get("coordinates", {}).get("coordinates", [0, 0])
        points.append(PointStruct(
            id=i + 1,
            vector=vector,
            payload={
                "mongo_id": str(loc["_id"]),
                "name": loc.get("name"),
                "category": loc.get("category"),
                "lat": lat,
                "lng": lng,
                "score": loc.get("live_scores", {}).get("overall", 50)
            }
        ))

    if points:
        qdrant.upsert(COLLECTION, points=points)

    return {"synced": len(points)}


@router.get("/search")
def semantic_search(query: str, lat: float = 19.076, lng: float = 72.877, limit: int = 8):
    model = get_model()
    qdrant = get_qdrant()

    vector = model.encode(query).tolist()
    results = qdrant.search(COLLECTION, query_vector=vector, limit=limit * 3)

    # filter by rough distance (±0.05 deg ≈ 5km)
    filtered = [
        r for r in results
        if abs(r.payload.get("lat", 0) - lat) < 0.05
        and abs(r.payload.get("lng", 0) - lng) < 0.05
    ][:limit]

    return [
        {
            "id": r.payload.get("mongo_id"),
            "name": r.payload.get("name"),
            "category": r.payload.get("category"),
            "lat": r.payload.get("lat"),
            "lng": r.payload.get("lng"),
            "score": r.payload.get("score"),
            "similarity": round(r.score, 3)
        }
        for r in filtered
    ]
