# Neuro Navigator

A community-driven platform helping neurodivergent people find sensory-friendly spaces.

## Quick Start

```bash
cp .env.example .env
# fill in your keys in .env

docker compose up -d
# services start on:
# API          → http://localhost:8080
# ML service   → http://localhost:8001
# Frontend     → http://localhost:3000
# Neo4j UI     → http://localhost:7474

# with observability stack:
docker compose -f docker-compose.yml -f docker-compose.observability.yml up -d
# Grafana  → http://localhost:3001  (admin / neuro123)
# Prometheus → http://localhost:9090
```

## Services

| Service | Language | Port | Purpose |
|---------|----------|------|---------|
| `api` | Rust / Actix-web | 8080 | REST API + WebSocket + gRPC |
| `notification` | Rust | — | Kafka workers, WhatsApp, Web Push |
| `ml` | Python / FastAPI | 8001 | Trends, quiet routing, embeddings |
| `web` | SvelteKit | 3000 | Frontend |

## Databases

| DB | Port | Used for |
|----|------|---------|
| Cassandra | 9042 | Sensory reports (time-series) |
| MongoDB | 27017 | Location metadata, users, favourites |
| Neo4j | 7687 | Guardian links, recommendations |
| TimescaleDB | 5432 | Guardian GPS history |
| Redis | 6379 | Cache, live scores, rate limiting |
| Qdrant | 6333 | Semantic vector search |

## Key Features

- **Interactive sensory map** — filter by sound, lighting, crowd, radius
- **AI natural language search** — "somewhere calm with natural light"
- **Crowdsourced reports** — real-time CRUD with Kafka event pipeline
- **Live dashboard** — currently calm locations via WebSocket
- **Predictive trends** — ML heatmap showing quietest times
- **Quiet route planner** — noise-weighted walking routes via OSM
- **Guardian system** — live GPS sharing + WhatsApp SOS alerts
- **AI chatbot** — Gemini tool-use agent with real DB access
- **Push notifications** — crowd spike alerts for starred places

## Architecture

```
User → SvelteKit → Rust API → [MongoDB, Cassandra, Neo4j, Redis]
                            → Kafka → Notification Worker → WhatsApp
                            → ML Service (gRPC) → Qdrant, OSM
```

## Env Variables

See `.env.example`. Required:
- `GEMINI_API_KEY` — for chatbot + AI search
- `MAPBOX_TOKEN` — for maps
- `JWT_SECRET` — for auth
- `WHATSAPP_TOKEN` + `WHATSAPP_PHONE_NUMBER_ID` — optional, for guardian alerts

## Demo Commands

```bash
# seed more Mumbai locations
curl -X POST localhost:8001/embeddings/sync

# view Kafka topics
docker exec -it neuro-navigator-kafka-1 \
  kafka-topics --list --bootstrap-server localhost:9092

# view Grafana
open http://localhost:3001

# view Jaeger traces (after k8s deploy with Istio)
kubectl port-forward -n neuro-navigator svc/jaeger 16686:16686
```
