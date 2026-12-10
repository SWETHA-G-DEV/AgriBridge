// Crop model for AgriBridge
#![forbid(unsafe_code)]

/// Details of a crop that a farmer wants to sell.
#[derive(Debug, Clone, PartialEq)]
pub struct Crop {
    pub name: String,
    pub quantity_kg: f64,
    pub village: String,
}

impl Crop {
    pub fn new(
        name: String,
        quantity_kg: f64,
        village: String,
    ) -> Self {
        Self {
            name,
            quantity_kg,
            village,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_tomato_crop() {
        let crop = Crop::new(
            "Tomato".to_string(),
            100.0,
            "Tharamangalam, Salem".to_string(),
        );

        assert_eq!(crop.name, "Tomato");
        assert_eq!(crop.quantity_kg, 100.0);
        assert_eq!(crop.village, "Tharamangalam, Salem");
    }
}
impl Crop {
    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.quantity_kg > 0.0
            && self.village.trim().len() > 0
    }
}#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn valid_crop_should_return_true() {
        let crop = Crop::new(
            "Tomato".to_string(),
            100.0,
            "Tharamangalam, Salem".to_string(),
        );

        assert!(crop.is_valid());
    }

    #[test]
    fn empty_crop_name_should_return_false() {
        let crop = Crop::new(
            "".to_string(),
            100.0,
            "Tharamangalam, Salem".to_string(),
        );

        assert!(!crop.is_valid());
    }
}