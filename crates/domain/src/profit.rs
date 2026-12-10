
#![forbid(unsafe_code)]

#[derive(Debug, Clone, PartialEq)]
pub struct NetPriceCalculation {
    pub quantity_kg: f64,
    pub price_per_kg: f64,
    pub transport_cost: f64,
    pub loading_cost: f64,
    pub commission: f64,
    pub other_expenses: f64,
}

impl NetPriceCalculation {
    pub fn gross_amount(&self) -> f64 {
        self.quantity_kg * self.price_per_kg
    }

    pub fn total_expenses(&self) -> f64 {
        self.transport_cost
            + self.loading_cost
            + self.commission
            + self.other_expenses
    }

    pub fn estimated_net_amount(&self) -> f64 {
        self.gross_amount() - self.total_expenses()
    }

    pub fn is_valid(&self) -> bool {
        self.quantity_kg.is_finite()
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

    pub fn has_loss(&self) -> bool {
        self.estimated_net_amount() < 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculate_farmer_net_amount() {
        let calculation = NetPriceCalculation {
            quantity_kg: 100.0,
            price_per_kg: 25.0,
            transport_cost: 200.0,
            loading_cost: 50.0,
            commission: 100.0,
            other_expenses: 50.0,
        };

        assert_eq!(calculation.gross_amount(), 2500.0);
        assert_eq!(calculation.total_expenses(), 400.0);
        assert_eq!(calculation.estimated_net_amount(), 2100.0);
        assert!(calculation.is_valid());
    }

    #[test]
    fn negative_transport_cost_should_be_invalid() {
        let calculation = NetPriceCalculation {
            quantity_kg: 100.0,
            price_per_kg: 25.0,
            transport_cost: -200.0,
            loading_cost: 50.0,
            commission: 100.0,
            other_expenses: 50.0,
        };

        assert!(!calculation.is_valid());
    }

    #[test]
    fn expenses_higher_than_sales_should_show_loss() {
        let calculation = NetPriceCalculation {
            quantity_kg: 100.0,
            price_per_kg: 10.0,
            transport_cost: 500.0,
            loading_cost: 200.0,
            commission: 100.0,
            other_expenses: 300.0,
        };

        assert_eq!(calculation.gross_amount(), 1000.0);
        assert_eq!(calculation.total_expenses(), 1100.0);
        assert!(calculation.has_loss());
    }
}
