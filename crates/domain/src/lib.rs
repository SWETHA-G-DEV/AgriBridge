#![forbid(unsafe_code)]

//! Core business rules for AgriBridge.

pub mod crop;
pub mod price;
pub mod profit;

/// Returns the name of this application.
pub fn application_name() -> &'static str {
    "AgriBridge"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_name_should_be_agribridge() {
        assert_eq!(application_name(), "AgriBridge");
    }
}
