//! A floating-point number type with a huge exponent range for incremental games.

mod cmp;

/// A floating-point number stored as `significand × 10^exponent`.
/// 
/// Either both parts are zero, or `1.0 <= |significand| < 10.0`.
/// 
/// Precision is limited to that of an [`f64`], and NaN and infinity
/// cannot be represented.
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
