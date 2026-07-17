#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// A fixed-point numerical representation with a granularity of 2^-20
/// The name Mibi comes from Micro (2^-20 is approximately 1 / million) and the binary affix -bi used in terms such as Mebibyte.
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

    #[must_use]
    #[inline]
    /// Adds two 'Mibi' values, saturating to `Mibi::MAX` if the result overflows.
    pub fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    #[inline]
    pub fn saturating_add_assign(&mut self, other: Self) {
        self.0 = self.0.saturating_add(other.0);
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

    #[must_use]
    #[inline]
    /// Adds two 'Mibi' values, saturating to `Mibi::MIN` if the result overflows.
    pub fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    #[inline]
    pub fn saturating_sub_assign(&mut self, other: Self) {
        self.0 = self.0.saturating_sub(other.0);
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

#[cfg(feature = "ops")]
impl std::ops::Add for Mibi {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        self.saturating_add(other)
    }
}

#[cfg(feature = "ops")]
impl std::ops::Sub for Mibi {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        self.saturating_sub(other)
    }
}

#[cfg(feature = "ops")]
impl std::ops::AddAssign for Mibi {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.saturating_add_assign(other);
    }
}

#[cfg(feature = "ops")]
impl std::ops::SubAssign for Mibi {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.saturating_sub_assign(other);
    }
}
