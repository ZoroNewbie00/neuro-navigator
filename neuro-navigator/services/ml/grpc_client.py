"""
grpc_client.py — used by the ML service to call the Rust location service
over gRPC instead of REST. 3-10x faster than JSON/HTTP for high-frequency
internal calls like route noise scoring.

Generated stubs would normally come from:
  python -m grpc_tools.protoc -I../../proto --python_out=. --grpc_python_out=. ../../proto/location.proto

For the hackathon we use a thin requests fallback so the service starts
even if the Rust gRPC server isn't up yet.
"""

import os
import grpc
import logging
from typing import Optional

logger = logging.getLogger(__name__)

LOCATION_SERVICE_ADDR = os.getenv("LOCATION_SERVICE_GRPC", "api:50051")

_channel: Optional[grpc.Channel] = None


def get_channel() -> grpc.Channel:
    global _channel
    if _channel is None:
        _channel = grpc.insecure_channel(
            LOCATION_SERVICE_ADDR,
            options=[
                ("grpc.keepalive_time_ms", 10000),
                ("grpc.keepalive_timeout_ms", 5000),
                ("grpc.keepalive_permit_without_calls", True),
            ],
        )
    return _channel


def get_locations_near(lat: float, lng: float, radius_km: float = 1.0, max_score: int = 100) -> list[dict]:
    """
    Call Rust location service via gRPC.
    Falls back to REST if gRPC is unavailable (dev mode).
    """
    try:
        import location_pb2
        import location_pb2_grpc

        stub = location_pb2_grpc.LocationServiceStub(get_channel())
        response = stub.GetNearbyLocations(
            location_pb2.NearbyRequest(
                lat=lat,
                lng=lng,
                radius_km=radius_km,
                max_score=max_score,
            ),
            timeout=3.0,
        )
        return [
            {
                "id": loc.id,
                "name": loc.name,
                "lat": loc.lat,
                "lng": loc.lng,
                "score": loc.current_score,
            }
            for loc in response.locations
        ]

    except (ImportError, grpc.RpcError) as e:
        logger.warning("gRPC unavailable (%s), falling back to REST", e)
        return _rest_fallback_locations(lat, lng, radius_km, max_score)


def _rest_fallback_locations(lat: float, lng: float, radius_km: float, max_score: int) -> list[dict]:
    """REST fallback when gRPC stubs aren't generated yet."""
    import requests
    api_url = os.getenv("API_URL", "http://api:8080")
    try:
        r = requests.get(
            f"{api_url}/api/locations",
            params={"lat": lat, "lng": lng, "radius_km": radius_km, "max_score": max_score},
            timeout=3,
        )
        return r.json() if r.ok else []
    except Exception as e:
        logger.error("REST fallback also failed: %s", e)
        return []
