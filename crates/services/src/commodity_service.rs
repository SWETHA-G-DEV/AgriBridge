#![forbid(unsafe_code)]

use agribridge_storage::commodity_repository::{self, CommodityName};
use sqlx::PgPool;

/// Fetch all commodity names for AgriBridge.
pub async fn get_all_commodities(pool: &PgPool) -> Result<Vec<CommodityName>, sqlx::Error> {
    commodity_repository::list_commodity_names(pool).await
}
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_all_commodities() {
        let pool = agribridge_storage::connect_from_env()
            .await
            .expect("Database connection failed");

        let commodities = get_all_commodities(&pool)
            .await
            .expect("Failed to fetch commodities");

        assert!(commodities.len() >= 3);

        for commodity in &commodities {
            println!(
                "Commodity: {}, Tamil: {}",
                commodity.name_en, commodity.name_ta
            );
        }
    }
}
