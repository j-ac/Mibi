/// A fixed-point numerical representation with a granularity of 2^-20
/// The name Mibi comes from Micro (2^-20 is approximately 1 / million) and the binary affix -bi used in terms such as Mebibyte.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mibi(i64);

impl Mibi {
    /// The maximum expressible value of a Mibi (approximately 8.79 Trillion).
    pub const MAX: Self = Self(i64::MAX);

    /// The minimum expressible value of a Mibi (approximately -8.79 Trillion).
    pub const MIN: Self = Self(i64::MIN);

    /// The smallest positive non-zero value representable by `Mibi` (2^-20)
    /// Or, in decimal: 0.00000095367431640625
    pub const EPSILON: Self = Self(1);

    /// The multiplier used to convert an f64 into raw Mibi integer units ($2^{20}$).
    const FROM_FLOAT_FACTOR: f64 = 2i64.pow(20) as f64;

    /// The scaling multiplier used to convert a raw Mibi integer to an f64 ($2^{-20}$).
    const SCALE_FACTOR: f64 = 1.0 / Mibi::FROM_FLOAT_FACTOR;

    /// Converts an `f64` into a `Mibi`, saturating if the value exceeds the allowable range.
    #[must_use]
    #[inline]
    pub fn from_f64(value: f64) -> Self {
        let scaled = (value * Self::FROM_FLOAT_FACTOR).round();
        let clamped = scaled.clamp(i64::MIN as f64, i64::MAX as f64);
        Self(clamped as i64)
    }

    // === ADDITION ===
    #[must_use]
    #[inline]
    /// Adds two 'Mibi' values, saturating to `Mibi::MAX` if the result overflows.
    pub fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    #[inline]
    pub fn saturating_add_assign(&mut self, other: Self) {
        *self = self.saturating_add(other);
    }

    #[must_use]
    #[inline]
    /// Adds two 'Mibi' values, panicking if the result overflows.
    pub fn strict_add(self, other: Self) -> Self {
        Self(self.0.strict_add(other.0))
    }

    #[must_use]
    #[inline]
    /// Adds two `Mibi` values, returning `None` if the result overflows.
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    // === SUBTRACTION ===
    #[must_use]
    #[inline]
    /// Adds two 'Mibi' values, saturating to `Mibi::MIN` if the result overflows.
    pub fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    #[inline]
    pub fn saturating_sub_assign(&mut self, other: Self) {
        *self = self.saturating_sub(other);
    }

    #[must_use]
    #[inline]
    /// Subtracts two `Mibi` values, panicking if the result overflows.
    pub fn strict_sub(self, other: Self) -> Self {
        Self(self.0.strict_sub(other.0))
    }

    #[must_use]
    #[inline]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    // === MULTIPLICATION ===
    #[must_use]
    #[inline]
    /// Multiplies two `Mibi` values, saturating to `Mibi::MAX`/`Mibi::MIN` if the result overflows.
    pub fn saturating_mul(self, other: Self) -> Self {
        let product = self.0 as i128 * other.0 as i128;
        Self(round_shift_20(product).clamp(Self::MIN.0 as i128, Self::MAX.0 as i128) as i64)
    }

    #[inline]
    pub fn saturating_mul_assign(&mut self, other: Self) {
        *self = self.saturating_mul(other);
    }

    #[must_use]
    #[inline]
    /// Multiplies two `Mibi` values, panicking if the result overflows.
    pub fn strict_mul(self, other: Self) -> Self {
        self.checked_mul(other)
            .expect("attempt to multiply with overflow")
    }

    #[must_use]
    #[inline]
    /// Multiplies two `Mibi` values, returning `None` if the result overflows.
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let product = self.0 as i128 * other.0 as i128;
        let rounded = round_shift_20(product);
        if (Self::MIN.0 as i128..=Self::MAX.0 as i128).contains(&rounded) {
            Some(Mibi(rounded as i64))
        } else {
            None
        }
    }

    // === SQUARE ROOT ===
    #[must_use]
    #[inline]
    /// Takes the square root of a `Mibi` value, returning `None` if it is negative.
    pub fn checked_sqrt(self) -> Option<Self> {
        if self.0 < 0 {
            return None;
        }
        let scaled = (self.0 as u128) << 20;
        Some(Self(scaled.isqrt() as i64))
    }

    #[must_use]
    #[inline]
    /// Takes the square root of a `Mibi` value, panicking if it is negative.
    pub fn strict_sqrt(self) -> Self {
        self.checked_sqrt()
            .expect("argument of integer square root cannot be negative")
    }

    #[inline]
    /// Takes the square root of a `Mibi` value in place, panicking if it is negative.
    pub fn strict_sqrt_assign(&mut self) {
        *self = self.strict_sqrt();
    }
}

/// Rescales a raw multiplication product back down to `Mibi`'s 2^-20 granularity.
///
/// Multiplying two `Mibi` raw values (each already scaled by 2^20) yield a
/// product scaled by 2^40; this divides that back down by 2^20, rounding to
/// the nearest integer with ties rounding away from zero (matching `from_f64`).
///
/// Returns an unclamped `i128` - callers are responsible for checking the
/// result fits in `i64::MIN..=i64::MAX` before recasting it. Not sound for
/// `value == i128::MIN` (negating it overflows);
fn round_shift_20(value: i128) -> i128 {
    const HALF: i128 = 1 << 19; // half of 2^20, added before shifting to round to nearest
    if value >= 0 {
        (value + HALF) >> 20
    } else {
        -((-value + HALF) >> 20)
    }
}

impl From<Mibi> for f64 {
    #[inline]
    fn from(mibi: Mibi) -> Self {
        (mibi.0 as f64) * Mibi::SCALE_FACTOR
    }
}

impl std::fmt::Debug for Mibi {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", f64::from(*self))
    }
}

impl std::fmt::Display for Mibi {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", f64::from(*self))
    }
}

impl std::ops::Add for Mibi {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        self.saturating_add(other)
    }
}

impl std::ops::Sub for Mibi {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        self.saturating_sub(other)
    }
}

impl std::ops::AddAssign for Mibi {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.saturating_add_assign(other);
    }
}

impl std::ops::SubAssign for Mibi {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.saturating_sub_assign(other);
    }
}

impl std::ops::Mul for Mibi {
    type Output = Self;
    #[inline]
    fn mul(self, other: Self) -> Self {
        self.saturating_mul(other)
    }
}

impl std::ops::MulAssign for Mibi {
    #[inline]
    fn mul_assign(&mut self, other: Self) {
        self.saturating_mul_assign(other);
    }
}
