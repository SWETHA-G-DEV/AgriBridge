#![forbid(unsafe_code)]

pub mod commodity_repository;
pub mod market_repository;
pub mod price_repository;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
pub async fn run_migrations(
    pool: &PgPool,
) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
}
/// Connect using DATABASE_URL from .env
pub async fn connect_from_env() -> Result<PgPool, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_database_connection() {
        let pool = connect_from_env()
            .await
            .expect("Database connection failed");

        let result: i32 = sqlx::query_scalar("SELECT 1")
            .fetch_one(&pool)
            .await
            .expect("Database query failed");

        assert_eq!(result, 1);

        println!("AgriBridge database connected successfully!");
    }
}
