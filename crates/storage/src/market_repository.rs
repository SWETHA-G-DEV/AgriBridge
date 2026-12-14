#![forbid(unsafe_code)]

use sqlx::PgPool;

#[derive(Debug, Clone, PartialEq)]
pub struct Market {
    pub name_en: String,
    pub name_ta: String,
    pub state: String,
    pub district: String,
}

/// Fetch all markets from PostgreSQL.
pub async fn list_markets(pool: &PgPool) -> Result<Vec<Market>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT name_en, name_ta, state, district
         FROM markets
         ORDER BY name_en",
    )
    .fetch_all(pool)
    .await?;

    let markets = rows
        .into_iter()
        .map(|(name_en, name_ta, state, district)| Market {
            name_en,
            name_ta,
            state,
            district,
        })
        .collect();

    Ok(markets)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_list_markets() {
        let pool = crate::connect_from_env()
            .await
            .expect("Database connection failed");

        let markets = list_markets(&pool).await.expect("Failed to fetch markets");

        assert!(markets.len() >= 3);

        for market in &markets {
            println!(
                "Market: {}, Tamil: {}, District: {}",
                market.name_en, market.name_ta, market.district
            );
        }
    }
}
