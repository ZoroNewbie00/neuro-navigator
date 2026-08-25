CREATE EXTENSION IF NOT EXISTS timescaledb;
CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE IF NOT EXISTS guardian_location_pings (
  user_id      UUID        NOT NULL,
  session_id   UUID        NOT NULL,
  pinged_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  lat          DOUBLE PRECISION NOT NULL,
  lng          DOUBLE PRECISION NOT NULL,
  accuracy_m   FLOAT,
  geom         GEOGRAPHY(POINT, 4326)
);

SELECT create_hypertable('guardian_location_pings', 'pinged_at',
  chunk_time_interval => INTERVAL '1 day',
  if_not_exists => TRUE
);

ALTER TABLE guardian_location_pings
  SET (timescaledb.compress,
       timescaledb.compress_orderby = 'pinged_at DESC',
       timescaledb.compress_segmentby = 'user_id');

SELECT add_compression_policy('guardian_location_pings', INTERVAL '7 days', if_not_exists => TRUE);
SELECT add_retention_policy('guardian_location_pings', INTERVAL '30 days', if_not_exists => TRUE);

CREATE INDEX IF NOT EXISTS idx_guardian_user_time
  ON guardian_location_pings (user_id, pinged_at DESC);
