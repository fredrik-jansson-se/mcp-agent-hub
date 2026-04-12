CREATE TABLE IF NOT EXISTS questions (
    id            TEXT NOT NULL PRIMARY KEY,
    question_text TEXT NOT NULL,
    submitted_at  TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'pending'
);
CREATE INDEX IF NOT EXISTS idx_questions_status ON questions (status);
