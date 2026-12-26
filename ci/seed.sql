-- CI test-ku mattum fixed sample data (unmaiyaana price illa)
INSERT INTO markets (name_en, name_ta, state, district) VALUES
 ('Salem Market', 'சேலம் சந்தை', 'Tamil Nadu', 'Salem'),
 ('Rasipuram Market', 'ராசிபுரம் சந்தை', 'Tamil Nadu', 'Namakkal'),
 ('Attur Market', 'ஆத்தூர் சந்தை', 'Tamil Nadu', 'Salem');
INSERT INTO commodities (name_en, name_ta) VALUES
 ('Tomato', 'தக்காளி'), ('Onion', 'வெங்காயம்'), ('Potato', 'உருளைக்கிழங்கு');
INSERT INTO price_observations
 (market_id, commodity_id, grade, price_date, min_paise, modal_paise, max_paise, source, status)
SELECT m.id, c.id, 'FAQ', DATE '2026-12-20', v.paise, v.paise, v.paise, 'CI', 'approved'
FROM (VALUES ('Salem Market', 2500), ('Rasipuram Market', 2900), ('Attur Market', 2700)) AS v(market, paise)
JOIN markets m ON m.name_en = v.market
JOIN commodities c ON c.name_en = 'Tomato';
