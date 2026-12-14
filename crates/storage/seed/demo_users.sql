-- AgriBridge: demo users (fake phone numbers, for demo only)

INSERT INTO users (id, name, phone, role, language) VALUES
    ('f0000000-0000-4000-8000-000000000001', 'Demo Farmer', '+919000000001', 'farmer', 'ta'),
    ('b0000000-0000-4000-8000-000000000002', 'Demo Buyer',  '+919000000002', 'buyer',  'en'),
    ('a0000000-0000-4000-8000-000000000003', 'Demo Admin',  '+919000000003', 'admin',  'en')
ON CONFLICT DO NOTHING;
