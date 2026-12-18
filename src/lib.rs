//! A floating-point number type with a huge exponent range for incremental games.

mod cmp;

/// A floating-point number stored as `significand × 10^exponent`.
/// 
/// Either both parts are zero, or `1.0 <= |significand| < 10.0`.
/// 
/// Precision is limited to that of an [`f64`], and NaN and infinity
/// cannot be represented.
/// 
/// # Examples
/// 
/// ```
/// use yarnball::Yarnball;
/// 
/// let small = Yarnball::from_f64(1_234.0);
/// assert_eq!(small.significand(), 1.234);
/// assert_eq!(small.exponent(), 3);
/// 
/// // Values can go far beyond `f64::MAX`.
/// let huge = Yarnball::new(1.234, 1_000_000);
/// assert!(huge > small);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Yarnball {
    significand: f64,
    exponent: i64,    
}

impl Yarnball {
    /// The smallest value that can be represented (-9.999999999999998e9223372036854775807).
    pub const MIN: Self = Self {
        significand: (-10f64).next_up(),
        exponent: i64::MAX,
    };

    /// The value zero (0e0).
    pub const ZERO: Self = Self {
        significand: 0.0,
        exponent: 0,
    };

    /// The largest value that can be represented (9.999999999999998e9223372036854775807).
    pub const MAX: Self = Self {
        significand: 10f64.next_down(),
        exponent: i64::MAX,
    };

    /// Returns the value's significand, which is either `0.0` or has an absolute
    /// value in `1.0..10.0`.
    #[must_use]
    #[inline]
    pub const fn significand(&self) -> f64 {
        self.significand
    }

    /// Returns the value's exponent.
    #[must_use]
    #[inline]
    pub const fn exponent(&self) -> i64 {
        self.exponent
    }
}

impl Yarnball {
    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is:
    /// - not finite
    /// - zero and `exponent` is not zero
    /// - nonzero and its absolute value is not in `1.0..10.0`
    #[must_use]
    #[inline]
    #[track_caller]
    pub const fn new(significand: f64, exponent: i64) -> Self {
        assert!(significand.is_finite(), "expected finite significand");

        if significand == 0.0 {
            assert!(exponent == 0, "expected zero exponent with zero significand");
            return Self::ZERO;
        }

        assert!(
            significand.abs() >= 1.0 && significand.abs() < 10.0,
            "expected absolute value of significand in `1.0..10.0`",
        );

        Self { significand, exponent }
    }

    /// Creates a value equal to `significand × 10^exponent`, normalizing it
    /// so that `1.0 <= |significand| < 10.0`.
    /// 
    /// Normalizing may introduce small floating-point rounding errors.
    /// 
    /// A zero `significand` gives [`ZERO`](Self::ZERO), no matter the `exponent`.
    /// 
    /// Returns [`None`] if the normalized exponent does not fit in an [`i64`].
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is not finite.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use yarnball::Yarnball;
    /// 
    /// assert_eq!(Yarnball::normalize(115.0, 2), Some(Yarnball::new(1.15, 4)));
    /// assert_eq!(Yarnball::normalize(10.0, i64::MAX), None);
    /// ```
    #[must_use]
    #[track_caller]
    pub fn normalize(mut significand: f64, mut exponent: i64) -> Option<Self> {
        assert!(significand.is_finite(), "expected finite significand, found {significand}");

        if significand == 0.0 {
            return Some(Self::ZERO);
        }

        while significand.abs() >= 10.0 {
            significand /= 10.0;
            exponent = exponent.checked_add(1)?;
        }

        while significand.abs() < 1.0 {
            significand *= 10.0;
            exponent = exponent.checked_sub(1)?;
        }
        
        Some(Self::new(significand, exponent))
    }

    /// Converts an [`f64`] into a [`Yarnball`].
    /// 
    /// Normalizing may introduce small floating-point rounding errors.
    /// 
    /// # Panics
    ///
    /// Panics if `value` is not finite.
    #[must_use]
    #[inline]
    #[track_caller]
    pub fn from_f64(value: f64) -> Self {
        Self::normalize(value, 0).expect("`f64` exponent should never overflow `i64`")
    }
}

impl Default for Yarnball {
    fn default() -> Self {
        Self::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::Yarnball;
    use std::panic::catch_unwind;

    #[test]
    fn zero_is_canonical() {
        assert_eq!(Yarnball::new(-0.0, 0), Yarnball::ZERO);
        assert_eq!(Yarnball::normalize(0.0, 100), Some(Yarnball::ZERO));
    }

    #[test]
    fn rejects_non_finite() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                catch_unwind(|| Yarnball::new(value, 0)).is_err(),
                "`new` should not accept {value}",
            );
            assert!(
                catch_unwind(|| Yarnball::normalize(value, 0)).is_err(),
                "`normalize` should not accept {value}",
            );
            assert!(
                catch_unwind(|| Yarnball::from_f64(value)).is_err(),
                "`from_f64` should not accept {value}",
            );
        }
    }

    #[test]
    #[should_panic = "expected absolute value of significand in `1.0..10.0`"]
    fn new_rejects_between_zero_and_one() {
        let _ = Yarnball::new(0.5, 0);
    }

    #[test]
    #[should_panic = "expected absolute value of significand in `1.0..10.0`"]
    fn new_rejects_ten() {
        let _ = Yarnball::new(10.0, 0);
    }

    #[test]
    #[should_panic = "expected zero exponent with zero significand"]
    fn new_rejects_zero_significand_and_nonzero_exponent() {
        let _ = Yarnball::new(0.0, 1);
    }

    #[test]
    fn normalize_exponent_out_of_range_is_none() {
        assert_eq!(Yarnball::normalize(10.0, i64::MAX), None);
        assert_eq!(Yarnball::normalize(0.1, i64::MIN), None);
    }
}
