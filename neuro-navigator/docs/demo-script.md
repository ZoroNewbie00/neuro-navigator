# Demo Script — 3 Minutes

## Setup (before judges arrive)

```bash
make up-full          # start everything
make seed             # embed Mumbai locations into Qdrant
open http://localhost:3000    # open frontend
open http://localhost:3001    # open Grafana (admin/neuro123)
```

Seed some reports so the map isn't empty:
```bash
# run this script to add demo reports
for i in 1 2 3 4; do
  curl -s -X POST http://localhost:8080/api/reports \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer demo_token" \
    -d "{\"location_id\":\"6500f1a2b3c4d5e6f7080910\",\"sound_level\":\"quiet\",\"lighting_type\":\"natural\",\"crowd_level\":\"spaced\",\"fragrance_level\":\"none\",\"notes\":\"Very peaceful on weekday mornings\"}"
  sleep 1
done
```

---

## The 3-Minute Flow

**0:00 — Open the map**
- Mumbai loaded, 4+ colour-coded pins visible (green = calm, amber = moderate)
- "This is the main map. Each pin's colour comes from real user reports — green means calm right now."

**0:20 — AI search**
- Type in the search bar: `somewhere calm for reading, no fluorescent lights`
- Map filters live, 2–3 green pins remain
- Toast shows: "Finding: quiet spaces with natural or dim lighting"
- "No keywords, no dropdowns — the AI parsed that into structured filters and queried the database."

**0:45 — Pin click**
- Click a green pin → bottom drawer opens
- Point to the sensory score: "22 out of 100 — Very Calm"
- Point to the AI briefing paragraph
- Switch to the Trends tab → heatmap appears
- "This is a gradient boosting model trained on historical reports. It's predicting quietest Tuesday–Thursday 9–11am."

**1:10 — Submit a live report**
- Tap Report tab
- Set: sound=loud, crowd=packed, lighting=fluorescent
- Hit submit
- **Watch the pin turn red in real time**
- "That report just went through Kafka into Cassandra, updated Redis, and the WebSocket pushed it to every connected client."

**1:35 — Chat**
- Switch to the Ask tab
- Type: `plan me a calm afternoon — park then bookstore`
- Watch the tool badges appear: `📍 searched nearby`, `📊 checked live score`
- Response appears with real location names and scores
- "Unlike a normal chatbot, this one can't make up locations. Every answer is pulled from live database queries via Gemini's function calling."
- Tap "View on map →" — jumps to map with those pins highlighted

**2:00 — Routes**
- Back on map, tap the directions icon between two locations
- Green quiet route vs grey direct route appears
- "32% quieter than the direct path — this is using OpenStreetMap's pedestrian graph weighted by our noise scores."

**2:20 — Architecture (show Grafana)**
- Switch to Grafana tab
- Point to the live panels: reports submitted, API p99 latency, Kafka consumer lag
- "Every report goes through Kafka — that's our event bus. Cassandra stores the time-series. MongoDB has the location metadata. Neo4j has the guardian relationships. Redis has the live scores. Qdrant has the semantic embeddings. The backend is Rust — no garbage collector, deterministic latency."

**2:45 — Close**
> "Most teams built a CRUD app with a map. We built a distributed system where every technology earns its place. The Cassandra partition key is designed for time-range queries. The Neo4j graph handles the guardian SOS routing. The calm colour palette isn't aesthetic — for a neurodivergent user in distress, a predictable UI is part of the product."

---

## Backup answers for judge questions

**"Why Rust?"**
> GC pauses in Java/Node are unpredictable. A user submitting a report while anxious needs under 50ms — guaranteed. Rust gives that with no runtime overhead.

**"Why Cassandra over Postgres?"**
> Sensory reports are append-only and time-partitioned. Cassandra's LSM-tree handles that workload with automatic TTL. A Postgres table with millions of reports would need manual partitioning and archival jobs.

**"How does the chatbot avoid hallucinating locations?"**
> It uses Gemini's function calling. The model can't answer until it calls one of our six tools, which query the actual database. The tool badges in the chat UI show exactly which database was queried for each response.

**"What happens if the notification service crashes?"**
> Kafka is the buffer. The consumer group offset is committed after successful processing. When the service restarts, it picks up from where it left off — no messages are lost. Panic alerts use a separate high-priority topic with a 3-retry + DLQ pattern.

**"Why Neo4j for the guardian relationship?"**
> A guardian lookup is a 2-hop graph traversal: User → HAS_GUARDIAN → Guardian. At 3+ hops (recommendations: User → SIMILAR → User → VISITED → Location), SQL joins degrade quadratically. Neo4j keeps it O(log n).
