CREATE TABLE IF NOT EXISTS agents (
    name           TEXT NOT NULL PRIMARY KEY,
    capabilities   TEXT NOT NULL DEFAULT '[]',
    registered_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
