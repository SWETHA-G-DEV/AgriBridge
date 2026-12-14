#![forbid(unsafe_code)]

use sqlx::PgPool;

#[derive(Debug, Clone, PartialEq)]
pub struct CommodityName {
    pub name_en: String,
    pub name_ta: String,
}

/// Fetch all commodity names from PostgreSQL.
pub async fn list_commodity_names(pool: &PgPool) -> Result<Vec<CommodityName>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT name_en, name_ta FROM commodities ORDER BY name_en",
    )
    .fetch_all(pool)
    .await?;

    let commodities = rows
        .into_iter()
        .map(|(name_en, name_ta)| CommodityName { name_en, name_ta })
        .collect();

    Ok(commodities)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_list_commodity_names() {
        let pool = crate::connect_from_env()
            .await
            .expect("Database connection failed");

        let commodities = list_commodity_names(&pool)
            .await
            .expect("Failed to fetch commodities");

        assert!(commodities.len() >= 3);

        for commodity in &commodities {
            println!(
                "English: {}, Tamil: {}",
                commodity.name_en, commodity.name_ta
            );
        }
    }
}
