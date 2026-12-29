CREATE TABLE walkers (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    phone VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE walker_availability (
    id BIGSERIAL PRIMARY KEY,
    walker_id BIGINT NOT NULL,
    available_from TIMESTAMPTZ NOT NULL,
    available_until TIMESTAMPTZ NOT NULL,

    FOREIGN KEY (walker_id)
        REFERENCES walkers(id)
        ON DELETE CASCADE,

    CHECK (available_until > available_from)
);

ALTER TABLE bookings
ADD COLUMN walker_id BIGINT;

ALTER TABLE bookings
ADD CONSTRAINT fk_bookings_walker
FOREIGN KEY (walker_id)
REFERENCES walkers(id);