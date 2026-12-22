#!/bin/bash
docker exec agribridge-db psql -U agribridge_user -d agribridge -c "DELETE FROM interests; DELETE FROM listings WHERE id <> '8788f878-0149-4d1f-888f-96142e851c07'; DELETE FROM demands WHERE id <> 'b1549151-af33-4308-a2a5-c01317204f5b'; UPDATE price_observations SET status = 'pending' WHERE source = 'DEMO_PENDING'; DELETE FROM price_observations WHERE source = 'ADMIN';"
