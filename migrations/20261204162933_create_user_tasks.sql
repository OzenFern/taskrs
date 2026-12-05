-- Add migration script here
CREATE TABLE user_tasks
(
    id   BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    done BOOLEAN DEFAULT FALSE
);