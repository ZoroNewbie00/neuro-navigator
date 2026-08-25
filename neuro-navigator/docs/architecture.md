# Architecture — Neuro Navigator

## Why each technology earns its place

### Rust (API + Notification services)
Java and Node.js have garbage collectors that pause unpredictably. A neurodivergent user submitting a report while feeling overwhelmed needs a response in under 50ms — guaranteed. Rust gives deterministic latency with no GC pauses and uses ~4x less memory than a comparable Node.js service.

### Apache Kafka
Every sensory report is an immutable event published to `sensory.reports.new`. The notification service, the dashboard worker, and the ML re-embedding pipeline all subscribe independently. If any worker is down, it catches up from the log when it restarts. This also means we can replay history to retrain ML models without re-collecting data.

**Topics:**
```
sensory.reports.new       ← new report submitted
alerts.crowd.spike        ← crowd jumped to crowded/packed
alerts.panic              ← SOS button pressed
alerts.user.frequented    ← place a user visits often just spiked
notifications.push        ← outbound push notification queue
notifications.retry       ← failed delivery retry queue
notifications.dlq         ← dead letter queue (exhausted retries)
guardian.location         ← GPS pings for guardian tracking
favourites.events         ← star/unstar actions for Neo4j sync
```

### Cassandra
Sensory reports are write-heavy, time-partitioned, and append-only — exactly what Cassandra's LSM-tree storage is designed for. Partition key `(location_id, report_date)` means all reports for a location on a given day are co-located on one node. Automatic TTL (90 days) removes old data without a maintenance job.

### MongoDB
Location metadata is semi-structured and varies by category — a pharmacy has different attributes than a park. MongoDB's document model handles this without null columns. The `2dsphere` index on `coordinates` powers the `$nearSphere` geo queries in under 10ms.

### Neo4j
Graph traversal answers questions that SQL joins can't do efficiently at 3+ hops:
- "Which users frequently visit this location?" (for alerts)
- "Who has guardian access to this user?" (for SOS routing)
- "Find locations that people with similar preferences find calm" (recommendations)

A 5-hop SQL join degrades exponentially. Neo4j native graph storage keeps it O(log n).

### TimescaleDB
Guardian GPS pings arrive every 10 seconds per user. That's millions of rows per week at scale. TimescaleDB partitions by day automatically, compresses chunks older than 7 days (90% space reduction), and drops data older than 30 days. A query for "show me today's route" hits exactly one time partition — no full table scan.

### Redis
Three distinct uses:
1. **Live location cache** — `live_location:{user_id}` with 35s TTL. Auto-expires if user goes offline.
2. **Calm locations sorted set** — `ZADD calm_locations_live {score} {location_id}`. Updated by the Kafka consumer. Sorted by sensory score ascending.
3. **Rate limiting** — `SET NX EX` prevents double-voting on reports and duplicate notifications.

### Qdrant (Vector DB)
When a user types "somewhere that feels like a forest — calm, earthy, natural", no keyword filter finds it. The `all-MiniLM-L6-v2` model embeds the query and the location descriptions into 384-dimensional space. HNSW (Hierarchical Navigable Small World) index reduces search from O(n) to O(log n) with 95%+ recall.

### SvelteKit
Svelte compiles away the framework at build time — no virtual DOM, no React runtime bundle. The final JS bundle is ~40% smaller than an equivalent Next.js app. For a user on a slow mobile network feeling overwhelmed, faster first paint matters.

### gRPC (internal)
The ML service calls the location service ~50 times per route-planning request (once per street segment). JSON over HTTP wastes 60% of bandwidth on field names. Protobuf over gRPC is schema-enforced at compile time and 3-10x faster to serialize.

### Istio (service mesh)
Zero-trust mTLS between every pod with zero code changes. The circuit breaker on the ML service means if the route planner is slow, the API returns a cached response rather than hanging. Jaeger distributed tracing shows the full latency breakdown of a panic alert: API → Kafka → worker → WhatsApp, with timing per hop.

### Prometheus + Grafana
The dashboard shows three numbers that matter during the demo:
- Panic alerts sent in the last hour
- API p99 latency (should be under 100ms)
- Kafka consumer lag (should be under 1000 messages)

## Data flow: report submitted

```
1. POST /api/reports
2. Rust validates, computes sensory_score
3. Write to Cassandra (primary store)
4. Update MongoDB live_scores (for map pins)
5. Add Neo4j REPORTED edge (for recommendations)
6. Publish to kafka: sensory.reports.new
                   ↓
   Notification worker consumes:
   7a. Update Redis calm_locations_live sorted set
   7b. If crowd=packed → publish alerts.crowd.spike
   7c. Check favourites → notify affected users
```

## Data flow: panic alert

```
1. POST /api/guardian/panic
2. Get live GPS from Redis (35s TTL)
3. Get guardian phone from Neo4j
4. Publish to kafka: alerts.panic (high priority)
                   ↓
   Panic worker consumes:
5. Format WhatsApp message with Google Maps link
6. Call Meta Cloud API
7. On failure → retry queue (3 attempts, exp backoff)
8. On exhausted retries → DLQ (engineers inspect)
```

## Sensory score formula

```
score = (sound_score + crowd_score + lighting_score + fragrance_score) / 4 * 1.2

sound:     silent=0, quiet=10, low_hum=20, moderate=40, loud=65, sudden_noises=80
crowd:     empty=0, spaced=10, moderate=25, crowded=50, packed=70
lighting:  natural=0, dim=5, bright=20, fluorescent=35, flickering=50
fragrance: none=0, mild=5, moderate=15, strong=30, overwhelming=45

capped at 100
```

Score buckets: 0–25 Very Calm · 26–45 Calm · 46–65 Moderate · 66+ Busy
