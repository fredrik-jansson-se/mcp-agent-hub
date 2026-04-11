CREATE TABLE IF NOT EXISTS messages (
    id       TEXT NOT NULL PRIMARY KEY,
    sender   TEXT NOT NULL,
    receiver TEXT NOT NULL,
    content  TEXT NOT NULL,
    sent_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX IF NOT EXISTS idx_messages_receiver ON messages (receiver);
