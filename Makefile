.PHONY: up down logs seed demo reset-db

# start all services
up:
	docker compose up -d
	@echo "waiting for services..."
	@sleep 8
	@echo ""
	@echo "  Frontend   → http://localhost:3000"
	@echo "  API        → http://localhost:8080"
	@echo "  ML service → http://localhost:8001"
	@echo "  Neo4j UI   → http://localhost:7474  (neo4j / password)"
	@echo "  MongoDB    → mongodb://localhost:27017"

# start with observability stack
up-full:
	docker compose -f docker-compose.yml -f docker-compose.observability.yml up -d
	@echo "  Grafana    → http://localhost:3001  (admin / neuro123)"
	@echo "  Prometheus → http://localhost:9090"

down:
	docker compose -f docker-compose.yml -f docker-compose.observability.yml down

logs:
	docker compose logs -f api notification ml

# seed Mumbai locations into vector DB
seed:
	curl -s -X POST http://localhost:8001/embeddings/sync | python3 -m json.tool

# demo: submit a fake report to trigger the live pipeline
# LOC must be a real Mongo ObjectId (24 hex chars); list them with:
#   curl "localhost:8080/api/locations?lat=19.076&lng=72.877"
demo-report:
	@echo "submitting a demo report..."
	@test -n "$(LOC)" || { echo "usage: make demo-report LOC=<objectid>"; exit 1; }
	curl -s -X POST http://localhost:8080/api/reports \
	  -H "Content-Type: application/json" \
	  -H "Authorization: Bearer demo" \
	  -d '{"location_id":"$(LOC)","sound_level":"quiet","lighting_type":"natural","crowd_level":"spaced","fragrance_level":"none"}' \
	  | python3 -m json.tool

# drop and recreate databases (dev only)
reset-db:
	docker compose stop cassandra mongodb neo4j timescale redis qdrant
	docker compose rm -f cassandra mongodb neo4j timescale redis qdrant
	docker volume rm neuro-navigator_cassandra-data neuro-navigator_mongo-data \
	  neuro-navigator_neo4j-data neuro-navigator_timescale-data \
	  neuro-navigator_redis-data neuro-navigator_qdrant-data 2>/dev/null || true
	docker compose up -d cassandra mongodb neo4j timescale redis qdrant
	@echo "databases recreated"

# frontend dev
web:
	cd apps/web && npm run dev

# view kafka topics
kafka-topics:
	docker exec -it $$(docker ps -q -f name=kafka) \
	  kafka-topics --list --bootstrap-server localhost:9092

# tail notification worker logs
notif-logs:
	docker compose logs -f notification

# run jaeger UI locally (after k8s deploy)
jaeger:
	kubectl port-forward -n neuro-navigator svc/jaeger 16686:16686 &
	open http://localhost:16686
