CREATE SCHEMA IF NOT EXISTS mcpmailbox;

CREATE TABLE IF NOT EXISTS mcpmailbox.messages (
    id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    sender    TEXT        NOT NULL,
    receiver  TEXT        NOT NULL,
    content   TEXT        NOT NULL,
    sent_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_mcpmailbox_messages_receiver
    ON mcpmailbox.messages (receiver);
