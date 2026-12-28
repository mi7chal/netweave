-- Migration 004: Security, constraint, and indexing hardening

-- 1. Allow /32 IPv4 and /128 IPv6 subnets in subnet validation trigger (<<= instead of <<)
CREATE OR REPLACE FUNCTION validate_ip_subnet_match()
RETURNS TRIGGER AS $$
DECLARE
    net_cidr CIDR;
BEGIN
    SELECT cidr INTO net_cidr FROM networks WHERE id = NEW.network_id;

    IF NOT (NEW.ip_address <<= net_cidr) THEN
        RAISE EXCEPTION 'IP % isn`t within the subnet %', NEW.ip_address, net_cidr;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- 2. Preserve services when their host device is deleted (device_id is nullable)
ALTER TABLE services DROP CONSTRAINT IF EXISTS services_device_id_fkey;
ALTER TABLE services
    ADD CONSTRAINT services_device_id_fkey
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE SET NULL;

-- 3. Standalone index for ip_address lookups during integration sync
CREATE INDEX IF NOT EXISTS idx_ip_addresses_ip_address ON ip_addresses(ip_address);
