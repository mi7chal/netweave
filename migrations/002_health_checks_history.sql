-- Migration 002: Add health checks history table
CREATE TABLE IF NOT EXISTS service_health_checks (
    id UUID PRIMARY KEY,
    service_id UUID NOT NULL REFERENCES services(id) ON DELETE CASCADE,
    status VARCHAR(10) NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index for optimized queries fetching recent logs for a service ordered by time
CREATE INDEX IF NOT EXISTS idx_health_checks_service_time
ON service_health_checks(service_id, timestamp DESC);

-- Drop unused audit trigger on services that causes massive database bloat during 60s health checks
DROP TRIGGER IF EXISTS audit_trigger_services ON services;
