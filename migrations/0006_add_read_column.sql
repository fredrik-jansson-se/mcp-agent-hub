ALTER TABLE messages ADD COLUMN read INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_messages_receiver_unread ON messages (receiver, read);
