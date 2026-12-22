CREATE TABLE login_lockouts (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    failed_count INT NOT NULL DEFAULT 0 CHECK (failed_count BETWEEN 0 AND 4),
    lock_level INT NOT NULL DEFAULT 0 CHECK (lock_level >= 0),
    locked_until TIMESTAMPTZ,
    last_failed_at TIMESTAMPTZ,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
