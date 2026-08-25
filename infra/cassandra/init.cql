CREATE KEYSPACE IF NOT EXISTS neuronavigator
  WITH replication = {'class': 'SimpleStrategy', 'replication_factor': 1};

USE neuronavigator;

CREATE TABLE IF NOT EXISTS sensory_reports (
  location_id   TEXT,
  report_date   DATE,
  reported_at   TIMESTAMP,
  report_id     UUID,
  user_id       UUID,
  sound_level   TEXT,
  lighting_type TEXT,
  crowd_level   TEXT,
  fragrance_level TEXT,
  sensory_score INT,
  notes         TEXT,
  confirmations INT,
  disputes      INT,
  PRIMARY KEY ((location_id, report_date), reported_at, report_id)
) WITH CLUSTERING ORDER BY (reported_at DESC)
  AND default_time_to_live = 7776000;

CREATE INDEX IF NOT EXISTS ON sensory_reports (user_id);

CREATE TABLE IF NOT EXISTS notification_log (
  id           UUID PRIMARY KEY,
  user_id      UUID,
  location_id  UUID,
  status       TEXT,
  message      TEXT,
  sent_at      TIMESTAMP,
  error        TEXT
);

CREATE TABLE IF NOT EXISTS report_votes (
  report_id UUID,
  user_id   UUID,
  vote_type TEXT,
  voted_at  TIMESTAMP,
  PRIMARY KEY (report_id, user_id)
);
