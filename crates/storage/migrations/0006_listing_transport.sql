ALTER TABLE listings
  ADD COLUMN IF NOT EXISTS transport_mode TEXT CHECK (transport_mode IN ('farmer_delivers','buyer_pickup')),
  ADD COLUMN IF NOT EXISTS vehicle_type TEXT,
  ADD COLUMN IF NOT EXISTS transport_paise BIGINT CHECK (transport_paise >= 0);
