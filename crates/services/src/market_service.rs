#![forbid(unsafe_code)]

use agribridge_storage::market_repository::{self, Market};
use sqlx::PgPool;

/// Fetch all available markets for AgriBridge.
pub async fn get_all_markets(pool: &PgPool) -> Result<Vec<Market>, sqlx::Error> {
    market_repository::list_markets(pool).await
}
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_all_markets() {
        let pool = agribridge_storage::connect_from_env()
            .await
            .expect("Database connection failed");

        let markets = get_all_markets(&pool)
            .await
            .expect("Failed to fetch markets");

        assert!(markets.len() >= 3);

        for market in &markets {
            println!("Market: {}, Tamil: {}", market.name_en, market.name_ta);
        }
    }
}
