DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM profiles WHERE email IS NOT NULL
        GROUP BY lower(email) HAVING count(*) > 1
    ) THEN
        RAISE EXCEPTION 'profiles.email has case-insensitive duplicates; resolve before retrying';
    END IF;
    IF EXISTS (
        SELECT 1 FROM users GROUP BY lower(identifier) HAVING count(*) > 1
    ) THEN
        RAISE EXCEPTION 'users.identifier has case-insensitive duplicates; resolve before retrying';
    END IF;
END $$;

ALTER TABLE users RENAME COLUMN identifier TO username;
ALTER TABLE users RENAME CONSTRAINT users_identifier_key TO users_username_key;
CREATE UNIQUE INDEX users_username_lower_key ON users (lower(username));
CREATE UNIQUE INDEX profiles_email_lower_key ON profiles (lower(email)) WHERE email IS NOT NULL;
