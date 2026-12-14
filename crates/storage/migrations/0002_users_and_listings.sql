-- AgriBridge: users and farmer listings

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    role TEXT NOT NULL,
    language TEXT NOT NULL DEFAULT 'ta',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (length(trim(name)) > 0),
    CHECK (role IN ('farmer', 'buyer', 'admin')),
    CHECK (language IN ('ta', 'en'))
);

CREATE TABLE IF NOT EXISTS listings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    farmer_id UUID NOT NULL REFERENCES users(id),
    commodity_id UUID NOT NULL REFERENCES commodities(id),
    quantity_kg INTEGER NOT NULL,
    village TEXT NOT NULL,
    harvest_date DATE NOT NULL,
    asking_paise BIGINT,
    status TEXT NOT NULL DEFAULT 'open',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (quantity_kg > 0 AND quantity_kg <= 1000000),
    CHECK (length(trim(village)) > 0),
    CHECK (asking_paise IS NULL OR asking_paise > 0),
    CHECK (status IN ('draft', 'open', 'matched', 'sold', 'withdrawn'))
);

CREATE INDEX IF NOT EXISTS listings_farmer_idx ON listings (farmer_id);
CREATE INDEX IF NOT EXISTS listings_commodity_status_idx ON listings (commodity_id, status);
