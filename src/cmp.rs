use crate::Yarnball;
use std::cmp::Ordering;

impl Ord for Yarnball {
    fn cmp(&self, other: &Self) -> Ordering {
        // Zero is always `+0.0`.
        let self_sign = self.significand.total_cmp(&0.0);
        let other_sign = other.significand.total_cmp(&0.0);

        match self_sign.cmp(&other_sign) {
            Ordering::Equal => {}
            unequal => return unequal,
        }

        // The signs are equal here.
        let exponents = match self_sign {
            Ordering::Less => other.exponent.cmp(&self.exponent),
            Ordering::Equal => Ordering::Equal,
            Ordering::Greater => self.exponent.cmp(&other.exponent),
        };

        exponents.then_with(|| self.significand.total_cmp(&other.significand))
    }
}

impl PartialOrd for Yarnball {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Yarnball {}

impl PartialEq for Yarnball {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
