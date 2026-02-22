CREATE TABLE webhooks (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    secret_key UUID NOT NULL,
    olvid_discussion_id INT NOT NULL,
    olvid_identity_key UUID NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);