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

type PriceRow = (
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
);

/// Fetch all price observations with commodity and market details.
pub async fn list_price_observations(pool: &PgPool) -> Result<Vec<PriceObservation>, sqlx::Error> {
    list_price_observations_filtered(pool, None, None, None).await
}

/// Fetch price observations, optionally filtered.
///
/// - `commodity`: exact English name, ignoring case (for example "tomato")
/// - `market`: part of the English market name, ignoring case (for example "salem")
/// - `status`: exact status (for example "approved")
///
/// A filter that is `None` is ignored.
pub async fn list_price_observations_filtered(
    pool: &PgPool,
    commodity: Option<&str>,
    market: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<PriceObservation>, sqlx::Error> {
    let rows = sqlx::query_as::<_, PriceRow>(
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
         WHERE ($1::text IS NULL OR lower(c.name_en) = lower($1::text))
           AND ($2::text IS NULL OR m.name_en ILIKE '%' || $2::text || '%')
           AND ($3::text IS NULL OR p.status = $3::text)
         ORDER BY p.price_date DESC, c.name_en, m.name_en",
    )
    .bind(commodity)
    .bind(market)
    .bind(status)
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
