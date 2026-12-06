-- Add migration script here

-- Create users table
CREATE TABLE users
(
    id            UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    email         TEXT        NOT NULL,
    password_hash TEXT        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Prevent duplicate email addresses (case-insensitive)
CREATE UNIQUE INDEX users_email_unique_idx
    ON users (LOWER(email));

TRUNCATE TABLE user_tasks;

-- Add user ownership to existing tasks
ALTER TABLE user_tasks
    ADD COLUMN user_id UUID REFERENCES users (id)
        ON DELETE CASCADE;

ALTER TABLE user_tasks
    ADD CONSTRAINT not_null_user_id
        NOT NULL user_id;

-- Index user_id for faster task lookups
CREATE INDEX user_tasks_user_id_idx
    ON user_tasks (user_id);
