import os
import math
import osmnx as ox
import networkx as nx
from fastapi import APIRouter, HTTPException
from pymongo import MongoClient

router = APIRouter()
ox.settings.use_cache = True
ox.settings.log_console = False


def haversine_m(lat1, lng1, lat2, lng2):
    R = 6371000
    dlat = math.radians(lat2 - lat1)
    dlng = math.radians(lng2 - lng1)
    a = math.sin(dlat/2)**2 + math.cos(math.radians(lat1)) * math.cos(math.radians(lat2)) * math.sin(dlng/2)**2
    return R * 2 * math.atan2(math.sqrt(a), math.sqrt(1 - a))


def geocode_place(place_name: str) -> tuple[float, float]:
    try:
        result = ox.geocode(f"{place_name}, Mumbai, India")
        return result[0], result[1]
    except Exception:
        # fallback to central mumbai
        return 19.0760, 72.8777


def get_noise_scores_near(lat, lng, radius_m=80) -> float:
    """pull average sensory score from MongoDB for locations near this point"""
    try:
        mongo = MongoClient(os.getenv("MONGODB_URI", "mongodb://mongodb:27017"))
        db = mongo["neuronavigator"]
        locations = list(db.locations.find({
            "coordinates": {
                "$nearSphere": {
                    "$geometry": {"type": "Point", "coordinates": [lng, lat]},
                    "$maxDistance": radius_m
                }
            }
        }))
        if not locations:
            return 50.0
        scores = [l.get("live_scores", {}).get("overall", 50) for l in locations]
        return sum(scores) / len(scores)
    except Exception:
        return 50.0


@router.get("/quiet")
def quiet_route(from_place: str, to_place: str):
    try:
        origin = geocode_place(from_place)
        destination = geocode_place(to_place)
    except Exception as e:
        raise HTTPException(status_code=400, detail=f"Could not geocode places: {e}")

    # bounding box with padding
    lats = [origin[0], destination[0]]
    lngs = [origin[1], destination[1]]
    north = max(lats) + 0.01
    south = min(lats) - 0.01
    east  = max(lngs) + 0.01
    west  = min(lngs) - 0.01

    try:
        G = ox.graph_from_bbox(north, south, east, west, network_type="walk")
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Could not load street graph: {e}")

    # weight each edge with noise score
    for u, v, data in G.edges(data=True):
        # midpoint of edge
        try:
            u_data = G.nodes[u]
            v_data = G.nodes[v]
            mid_lat = (u_data["y"] + v_data["y"]) / 2
            mid_lng = (u_data["x"] + v_data["x"]) / 2
        except Exception:
            mid_lat, mid_lng = origin

        noise = get_noise_scores_near(mid_lat, mid_lng)

        # highway type bonus/penalty
        highway = data.get("highway", "")
        if isinstance(highway, list):
            highway = highway[0]
        osm_factor = 0
        if highway in ["primary", "secondary", "trunk"]:
            osm_factor = 25
        elif highway in ["footway", "path", "pedestrian", "steps"]:
            osm_factor = -15
        elif highway == "residential":
            osm_factor = -5

        base_length = data.get("length", 50)
        noise_multiplier = 1 + (noise + osm_factor) / 150
        data["quiet_weight"] = base_length * max(0.5, noise_multiplier)

    orig_node = ox.nearest_nodes(G, origin[1], origin[0])
    dest_node = ox.nearest_nodes(G, destination[1], destination[0])

    try:
        quiet_path = nx.shortest_path(G, orig_node, dest_node, weight="quiet_weight")
        direct_path = nx.shortest_path(G, orig_node, dest_node, weight="length")
    except nx.NetworkXNoPath:
        raise HTTPException(status_code=404, detail="no walkable path found between those places")

    def path_noise(path):
        total = 0
        for i in range(len(path) - 1):
            data = G.get_edge_data(path[i], path[i+1], 0) or {}
            total += data.get("quiet_weight", 50)
        return total / max(len(path), 1)

    def path_length_m(path):
        total = 0
        for i in range(len(path) - 1):
            data = G.get_edge_data(path[i], path[i+1], 0) or {}
            total += data.get("length", 0)
        return total

    quiet_noise = path_noise(quiet_path)
    direct_noise = path_noise(direct_path)
    quiet_len = path_length_m(quiet_path)
    saved_pct = max(0, round((direct_noise - quiet_noise) / max(direct_noise, 1) * 100))

    # convert to geojson
    def to_geojson(path):
        coords = []
        for node in path:
            n = G.nodes[node]
            coords.append([n["x"], n["y"]])
        return {"type": "LineString", "coordinates": coords}

    return {
        "quiet_route": to_geojson(quiet_path),
        "normal_route": to_geojson(direct_path),
        "noise_saved_pct": saved_pct,
        "duration_min": round(quiet_len / 80),  # ~80m/min walking
        "distance_km": round(quiet_len / 1000, 2),
        "quietest_street": "quieter residential streets"
    }
