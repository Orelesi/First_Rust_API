CREATE TABLE bookings(
    id BIGSERIAL PRIMARY KEY,
    owner_id BIGINT NOT NULL,
    dog_id BIGINT NOT NULL,
    scheduled_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    duration_minutes INTEGER NOT NULL CHECK (duration_minutes > 0),
    status VARCHAR(20) NOT NULL DEFAULT 'scheduled' CHECK (status IN ('scheduled', 'cancelled')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (dog_id, owner_id) REFERENCES dogs(id, owner_id)
)