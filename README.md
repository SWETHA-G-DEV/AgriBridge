# AgriBridge

A web app that connects farmers and buyers, with local market prices.
Rust (Axum) backend, PostgreSQL, plain HTML/JS frontend. English and Tamil.

## Features
- Market prices with 7 and 30 day averages, old-price label and offline note
- Market comparison after market fee and transport cost
- Farmer crop listings (variety, grade, location) and buyer demands (date window, pickup radius)
- Matching, interest and accept flow; phone numbers are shown only after acceptance
- Admin price entry, CSV import and audit log
- GitHub Actions tests

## Run with sample data

    docker compose up -d
    docker exec agribridge-db createdb -U agribridge_user -T template0 agridemo
    docker exec -i agribridge-db psql -U agribridge_user -d agridemo < schema.sql
    docker exec -i agribridge-db psql -U agribridge_user -d agridemo < ci/seed.sql
    DATABASE_URL=postgres://agribridge_user:agribridge_dev_password@127.0.0.1:5432/agridemo cargo run -p agribridge-server

Wait a few seconds after the first command so the database can start.
Open http://127.0.0.1:3000. Sample prices are not real market prices.

To make a registered user an admin:

    docker exec agribridge-db psql -U agribridge_user -d agridemo -c "UPDATE users SET role='admin' WHERE phone='PHONE';"

## Not done yet
- SMS OTP verification
- Transport cost in the server net price API (the comparison screen does include it)
- Radius filter for market prices
