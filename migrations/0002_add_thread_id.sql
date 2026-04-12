ALTER TABLE messages ADD COLUMN thread_id TEXT;
CREATE INDEX IF NOT EXISTS idx_messages_receiver_thread ON messages (receiver, thread_id);
