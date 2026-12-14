#![forbid(unsafe_code)]

use agribridge_storage::price_repository::{self, PriceObservation};
use sqlx::PgPool;

/// Fetch all available market price observations.
pub async fn get_all_prices(pool: &PgPool) -> Result<Vec<PriceObservation>, sqlx::Error> {
    price_repository::list_price_observations(pool).await
}
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_all_prices() {
        let pool = agribridge_storage::connect_from_env()
            .await
            .expect("Database connection failed");

        let prices = get_all_prices(&pool).await.expect("Failed to fetch prices");

        println!("Total price records: {}", prices.len());

        for price in &prices {
            println!(
                "Crop: {}, Market: {}, Modal price: {} paise",
                price.commodity_name_en, price.market_name_en, price.modal_paise
            );
        }
    }
}
