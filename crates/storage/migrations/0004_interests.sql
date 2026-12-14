-- AgriBridge: interests (handshake between a listing and a demand)

CREATE TABLE IF NOT EXISTS interests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    listing_id UUID NOT NULL REFERENCES listings(id),
    demand_id UUID NOT NULL REFERENCES demands(id),
    initiated_by TEXT NOT NULL,
    farmer_accepted_at TIMESTAMPTZ,
    buyer_accepted_at TIMESTAMPTZ,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (listing_id, demand_id),
    CHECK (initiated_by IN ('farmer', 'buyer')),
    CHECK (status IN ('pending', 'accepted', 'declined'))

);

CREATE INDEX IF NOT EXISTS interests_listing_idx ON interests (listing_id);
CREATE INDEX IF NOT EXISTS interests_demand_idx ON interests (demand_id);
