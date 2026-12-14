-- AgriBridge: buyer demands

CREATE TABLE IF NOT EXISTS demands (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    buyer_id UUID NOT NULL REFERENCES users(id),
    commodity_id UUID NOT NULL REFERENCES commodities(id),
    qty_min_kg INTEGER NOT NULL,
    qty_max_kg INTEGER NOT NULL,
    offer_paise BIGINT,
    needed_by DATE NOT NULL,
    status TEXT NOT NULL DEFAULT 'open',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (qty_min_kg > 0 AND qty_min_kg <= qty_max_kg AND qty_max_kg <= 1000000),
    CHECK (offer_paise IS NULL OR offer_paise > 0),

    CHECK (status IN ('open', 'matched', 'closed', 'withdrawn'))
);

CREATE INDEX IF NOT EXISTS demands_buyer_idx ON demands (buyer_id);
CREATE INDEX IF NOT EXISTS demands_commodity_status_idx ON demands (commodity_id, status);
