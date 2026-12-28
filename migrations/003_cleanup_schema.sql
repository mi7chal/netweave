-- Migration 003: Clean up unused audit triggers, legacy audit/secret tables, and redundant indexes

DROP TRIGGER IF EXISTS audit_trigger_users ON users;
DROP TRIGGER IF EXISTS audit_trigger_networks ON networks;
DROP TRIGGER IF EXISTS audit_trigger_devices ON devices;
DROP TRIGGER IF EXISTS audit_trigger_interfaces ON interfaces;
DROP TRIGGER IF EXISTS audit_trigger_ip_addresses ON ip_addresses;
DROP TRIGGER IF EXISTS audit_trigger_services ON services;

DROP FUNCTION IF EXISTS generic_audit_log_func();

DROP TABLE IF EXISTS audit_logs CASCADE;
DROP TABLE IF EXISTS service_secrets CASCADE;

DROP INDEX IF EXISTS idx_networks_cidr;
DROP INDEX IF EXISTS idx_users_username;
DROP INDEX IF EXISTS idx_users_email;
