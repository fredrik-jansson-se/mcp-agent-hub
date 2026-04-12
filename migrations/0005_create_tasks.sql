CREATE TABLE IF NOT EXISTS tasks (
    id             TEXT NOT NULL PRIMARY KEY,
    description    TEXT NOT NULL,
    metadata       TEXT,
    status         TEXT NOT NULL DEFAULT 'pending'
                       CHECK (status IN ('pending', 'in-progress', 'completed', 'failed')),
    owner_agent    TEXT,
    result         TEXT,
    failure_reason TEXT,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks (status);
