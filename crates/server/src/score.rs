//! Match score between a farmer listing and a buyer demand (0 to 100).
//! Price 50, quantity 30, timing 20. Pure functions, no database.

pub struct Score {
    pub price: u32,
    pub quantity: u32,
    pub timing: u32,
}

impl Score {
    pub fn total(&self) -> u32 {
        self.price + self.quantity + self.timing
    }
}

/// 50 if asking <= offer. Falls to 0 when asking is 50% above the offer.
/// If either price is missing, a neutral 25.
pub fn price_score(asking: Option<i64>, offer: Option<i64>) -> u32 {
    match (asking, offer) {
        (Some(a), Some(o)) if a > 0 && o > 0 => {
            if a <= o {
                50
            } else {
                let gap = (a - o) as f64 / o as f64;
                let s = 50.0 * (1.0 - gap / 0.5);
                s.clamp(0.0, 50.0).round() as u32
            }
        }
        _ => 25,
    }
}

/// 30 inside the buyer range, 15 above the range, 0 below the minimum.
pub fn quantity_score(quantity: i32, min: i32, max: i32) -> u32 {
    if quantity < min {
        0
    } else if quantity <= max {
        30
    } else {
        15
    }
}

/// days_slack = needed_by - harvest_date. 20 if harvest is on time, else 0.
pub fn timing_score(days_slack: i32) -> u32 {
    if days_slack >= 0 { 20 } else { 0 }
}

pub fn score(
    quantity: i32,
    qty_min: i32,
    qty_max: i32,
    asking: Option<i64>,
    offer: Option<i64>,
    days_slack: i32,
) -> Score {
    Score {
        price: price_score(asking, offer),

        quantity: quantity_score(quantity, qty_min, qty_max),
        timing: timing_score(days_slack),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_cases() {
        assert_eq!(price_score(Some(2650), Some(2800)), 50);
        assert_eq!(price_score(Some(2500), Some(2000)), 25);
        assert_eq!(price_score(Some(3000), Some(2000)), 0);
        assert_eq!(price_score(None, Some(2000)), 25);
    }

    #[test]
    fn quantity_cases() {
        assert_eq!(quantity_score(100, 50, 200), 30);
        assert_eq!(quantity_score(300, 50, 200), 15);
        assert_eq!(quantity_score(10, 50, 200), 0);
    }

    #[test]
    fn timing_cases() {
        assert_eq!(timing_score(5), 20);
        assert_eq!(timing_score(0), 20);
        assert_eq!(timing_score(-1), 0);
    }

    #[test]

    fn demo_data_scores_100() {
        let s = score(100, 50, 200, Some(2650), Some(2800), 5);
        assert_eq!(s.total(), 100);
    }
}
