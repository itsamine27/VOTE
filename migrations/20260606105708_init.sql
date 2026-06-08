
-- Add migration script here
CREATE TABLE Ballot(
    id SERIAL PRIMARY KEY,
    candidate VARCHAR NOT NULL UNIQUE,
    num_of_votes BIGINT NOT NULL DEFAULT 0
);
