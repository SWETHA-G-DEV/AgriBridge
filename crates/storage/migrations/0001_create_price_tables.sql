-- AgriBridge: Initial price data schema

CREATE TABLE commodities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name_en TEXT NOT NULL,
    name_ta TEXT NOT NULL,
    agmarknet_code TEXT UNIQUE,
    icon TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (length(trim(name_en)) > 0),
    CHECK (length(trim(name_ta)) > 0)
);

CREATE TABLE varieties (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    commodity_id UUID NOT NULL REFERENCES commodities(id),
    name_en TEXT NOT NULL,
    name_ta TEXT NOT NULL,
    agmarknet_code TEXT UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (length(trim(name_en)) > 0),
    CHECK (length(trim(name_ta)) > 0)
);

CREATE TABLE markets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name_en TEXT NOT NULL,
    name_ta TEXT NOT NULL,
    state TEXT NOT NULL,
    district TEXT NOT NULL,
    location geography(Point, 4326),
    fee_bps INTEGER NOT NULL DEFAULT 0,
    agmarknet_code TEXT UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (fee_bps >= 0)
);

CREATE INDEX markets_location_idx
ON markets USING GIST (location);

CREATE TABLE ingest_runs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source TEXT NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    finished_at TIMESTAMPTZ,
    counts JSONB NOT NULL DEFAULT '{}'::jsonb,
    errors JSONB NOT NULL DEFAULT '[]'::jsonb
);

CREATE TABLE price_observations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    market_id UUID NOT NULL REFERENCES markets(id),
    commodity_id UUID NOT NULL REFERENCES commodities(id),
    variety_id UUID REFERENCES varieties(id),
    grade TEXT NOT NULL,
    price_date DATE NOT NULL,
    min_paise BIGINT NOT NULL,
    modal_paise BIGINT NOT NULL,
    max_paise BIGINT NOT NULL,
    source TEXT NOT NULL,
    ingest_run_id UUID REFERENCES ingest_runs(id),
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (min_paise > 0),
    CHECK (min_paise <= modal_paise),
    CHECK (modal_paise <= max_paise),
    CHECK (max_paise <= 100000000),
    UNIQUE NULLS NOT DISTINCT (
        market_id, commodity_id, variety_id,
        grade, price_date, source
    )
);

CREATE TABLE quarantined_rows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ingest_run_id UUID NOT NULL REFERENCES ingest_runs(id),
    raw_row JSONB NOT NULL,
    reason TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
