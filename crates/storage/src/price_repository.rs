#![forbid(unsafe_code)]

use sqlx::PgPool;

#[derive(Debug, Clone, PartialEq)]
pub struct PriceObservation {
    pub commodity_name_en: String,
    pub commodity_name_ta: String,
    pub market_name_en: String,
    pub market_name_ta: String,
    pub grade: String,
    pub price_date: String,
    pub min_paise: i64,
    pub modal_paise: i64,
    pub max_paise: i64,
    pub source: String,
    pub status: String,
}

/// Fetch price observations with commodity and market details.
pub async fn list_price_observations(pool: &PgPool) -> Result<Vec<PriceObservation>, sqlx::Error> {
    let rows = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            String,
            String,
            String,
            i64,
            i64,
            i64,
            String,
            String,
        ),
    >(
        "SELECT
            c.name_en,
            c.name_ta,
            m.name_en,
            m.name_ta,
            p.grade,
            p.price_date::text,
            p.min_paise,
            p.modal_paise,
            p.max_paise,
            p.source,
            p.status
         FROM price_observations p
         JOIN commodities c ON c.id = p.commodity_id
         JOIN markets m ON m.id = p.market_id
         ORDER BY p.price_date DESC, c.name_en, m.name_en",
    )
    .fetch_all(pool)
    .await?;

    let observations = rows
        .into_iter()
        .map(
            |(
                commodity_name_en,
                commodity_name_ta,
                market_name_en,
                market_name_ta,
                grade,
                price_date,
                min_paise,
                modal_paise,
                max_paise,
                source,
                status,
            )| PriceObservation {
                commodity_name_en,
                commodity_name_ta,
                market_name_en,
                market_name_ta,
                grade,
                price_date,
                min_paise,
                modal_paise,
                max_paise,
                source,
                status,
            },
        )
        .collect();

    Ok(observations)
}
