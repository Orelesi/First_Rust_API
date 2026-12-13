CREATE TABLE dogs (
    id BIGSERIAL PRIMARY KEY,
    owner_id BIGINT NOT NULL,
    name VARCHAR(100) NOT NULL,
    breed VARCHAR(255) NOT NULL,
    age INTEGER NOT NULL CHECK (age >= 0),
    FOREIGN KEY (owner_id) REFERENCES owners(id),
    UNIQUE (id, owner_id)
)