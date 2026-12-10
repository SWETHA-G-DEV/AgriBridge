#![forbid(unsafe_code)]

/// Market price details for a crop.
#[derive(Debug, Clone, PartialEq)]
pub struct CropPrice {
    pub crop_name: String,
    pub price_per_kg: f64,
    pub market_name: String,
}

impl CropPrice {
    pub fn new(
        crop_name: String,
        price_per_kg: f64,
        market_name: String,
    ) -> Self {
        Self {
            crop_name,
            price_per_kg,
            market_name,
        }
    }
}
impl CropPrice {
    pub fn is_valid(&self) -> bool {
        !self.crop_name.trim().is_empty()
            && self.price_per_kg > 0.0
            && self.market_name.trim().len() > 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_crop_price_should_return_true() {
        let price = CropPrice::new(
            "Tomato".to_string(),
            25.0,
            "Salem Market".to_string(),
        );

        assert!(price.is_valid());
    }

    #[test]
    fn zero_price_should_return_false() {
        let price = CropPrice::new(
            "Tomato".to_string(),
            0.0,
            "Salem Market".to_string(),
        );

        assert!(!price.is_valid());
    }
}