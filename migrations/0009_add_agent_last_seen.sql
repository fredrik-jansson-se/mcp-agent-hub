ALTER TABLE agents ADD COLUMN last_seen TEXT;
UPDATE agents SET last_seen = registered_at WHERE last_seen IS NULL;
