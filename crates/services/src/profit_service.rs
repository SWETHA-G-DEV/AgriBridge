#![forbid(unsafe_code)]

use crate::price_service::get_all_prices;
use sqlx::PgPool;

#[derive(Debug, Clone, PartialEq)]
pub struct MarketProfit {
    pub market_name: String,
    pub price_per_kg: f64,
    pub quantity_kg: f64,
    pub transport_cost: f64,
    pub loading_cost: f64,
    pub commission: f64,
    pub other_expenses: f64,
}

impl MarketProfit {
    pub fn gross_amount(&self) -> f64 {
        self.quantity_kg * self.price_per_kg
    }

    pub fn total_expenses(&self) -> f64 {
        self.transport_cost + self.loading_cost + self.commission + self.other_expenses
    }

    pub fn net_amount(&self) -> f64 {
        self.gross_amount() - self.total_expenses()
    }

    pub fn is_valid(&self) -> bool {
        !self.market_name.trim().is_empty()
            && self.quantity_kg.is_finite()
            && self.quantity_kg > 0.0
            && self.price_per_kg.is_finite()
            && self.price_per_kg > 0.0
            && self.transport_cost.is_finite()
            && self.transport_cost >= 0.0
            && self.loading_cost.is_finite()
            && self.loading_cost >= 0.0
            && self.commission.is_finite()
            && self.commission >= 0.0
            && self.other_expenses.is_finite()
            && self.other_expenses >= 0.0
    }
}

/// Find the market offering the highest estimated net amount.
pub fn best_market(markets: &[MarketProfit]) -> Option<&MarketProfit> {
    markets
        .iter()
        .filter(|market| market.is_valid())
        .max_by(|a, b| a.net_amount().total_cmp(&b.net_amount()))
}

/// Fetch market prices for a selected crop and farmer quantity.
pub async fn get_crop_market_prices(
    pool: &PgPool,
    crop_name: &str,
    quantity_kg: f64,
) -> Result<Vec<MarketProfit>, sqlx::Error> {
    let prices = get_all_prices(pool).await?;

    if !quantity_kg.is_finite() || quantity_kg <= 0.0 {
        return Ok(Vec::new());
    }

    let mut latest_by_market =
        std::collections::HashMap::<String, (String, i64)>::new();

    for price in prices {
        if !price.commodity_name_en.eq_ignore_ascii_case(crop_name)
            || price.status != "approved"
        {
            continue;
        }

        let market_key = price.market_name_en.clone();

        let replace = latest_by_market
            .get(&market_key)
            .map(|(date, _)| price.price_date > *date)
            .unwrap_or(true);

        if replace {
            latest_by_market.insert(
                market_key,
                (price.price_date, price.modal_paise),
            );
        }
    }

    let mut markets: Vec<MarketProfit> = latest_by_market
        .into_iter()
        .map(|(market_name, (_, modal_paise))| MarketProfit {
            market_name,
            price_per_kg: modal_paise as f64 / 100.0,
            quantity_kg,
            transport_cost: 0.0,
            loading_cost: 0.0,
            commission: 0.0,
            other_expenses: 0.0,
        })
        .collect();

    markets.sort_by(|a, b| a.market_name.cmp(&b.market_name));

    Ok(markets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_best_market_calculation() {
        let markets = vec![
            MarketProfit {
                market_name: "Salem Market".to_string(),
                price_per_kg: 25.0,
                quantity_kg: 100.0,
                transport_cost: 200.0,
                loading_cost: 50.0,
                commission: 100.0,
                other_expenses: 50.0,
            },
            MarketProfit {
                market_name: "Attur Market".to_string(),
                price_per_kg: 27.0,
                quantity_kg: 100.0,
                transport_cost: 100.0,
                loading_cost: 50.0,
                commission: 100.0,
                other_expenses: 50.0,
            },
        ];

        let best = best_market(&markets).unwrap();

        assert_eq!(best.market_name, "Attur Market");
        assert_eq!(best.gross_amount(), 2700.0);
        assert_eq!(best.total_expenses(), 300.0);
        assert_eq!(best.net_amount(), 2400.0);

        println!("Best market: {}", best.market_name);
        println!("Estimated net amount: Rs.{}", best.net_amount());
    }

    #[test]
    fn test_invalid_profit_inputs() {
        let invalid_market = MarketProfit {
            market_name: "Salem Market".to_string(),
            price_per_kg: 25.0,
            quantity_kg: 100.0,
            transport_cost: -200.0,
            loading_cost: 50.0,
            commission: 100.0,
            other_expenses: 50.0,
        };

        assert!(!invalid_market.is_valid());
        println!("Invalid input correctly rejected!");
    }

    #[test]
    fn test_valid_profit_inputs() {
        let valid_market = MarketProfit {
            market_name: "Attur Market".to_string(),
            price_per_kg: 27.0,
            quantity_kg: 100.0,
            transport_cost: 100.0,
            loading_cost: 50.0,
            commission: 100.0,
            other_expenses: 50.0,
        };

        assert!(valid_market.is_valid());
        println!("Valid input accepted!");
    }

    #[tokio::test]
    async fn test_get_tomato_market_prices() {
        let pool = agribridge_storage::connect_from_env()
            .await
            .expect("Database connection failed");

        let markets = get_crop_market_prices(&pool, "Tomato", 100.0)
            .await
            .expect("Failed to fetch Tomato prices");

        assert_eq!(markets.len(), 3);

        let best = best_market(&markets).unwrap();

        println!("Best Tomato Market: {}", best.market_name);
        println!("Best Price: Rs.{} per kg", best.price_per_kg);
        println!("Gross amount for 100 kg: Rs.{}", best.gross_amount());

        assert_eq!(best.market_name, "Rasipuram Market");
        assert_eq!(best.price_per_kg, 29.0);
        assert_eq!(best.gross_amount(), 2900.0);

        for market in &markets {
            println!(
                "Market: {}, Price: Rs.{} per kg",
                market.market_name, market.price_per_kg
            );
        }
    }
}
