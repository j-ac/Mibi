use nabi::Mibi;

// A raw unit smaller than EPSILON doesn't exist; 2^-20 is exact in f64, so this
// pins EPSILON's magnitude precisely via the public API (no access to the raw i64).
const EPSILON_F64: f64 = 0.000_000_953_674_316_406_25; // 2^-20, exact in f64

// === from_f64 ===

#[test]
fn from_f64_zero() {
    assert_eq!(format!("{}", Mibi::from_f64(0.0)), "0");
}

#[test]
fn from_f64_positive_intermediary() {
    assert_eq!(format!("{}", Mibi::from_f64(2.5)), "2.5");
}

#[test]
fn from_f64_negative_intermediary() {
    assert_eq!(format!("{}", Mibi::from_f64(-2.5)), "-2.5");
}

#[test]
fn from_f64_saturates_at_positive_extreme() {
    assert_eq!(Mibi::from_f64(f64::MAX), Mibi::MAX);
    assert_eq!(Mibi::from_f64(f64::INFINITY), Mibi::MAX);
}

#[test]
fn from_f64_saturates_at_negative_extreme() {
    assert_eq!(Mibi::from_f64(f64::MIN), Mibi::MIN);
    assert_eq!(Mibi::from_f64(f64::NEG_INFINITY), Mibi::MIN);
}

#[test]
fn from_f64_pins_epsilon_exactly() {
    assert_eq!(Mibi::from_f64(EPSILON_F64), Mibi::EPSILON);
}

#[test]
fn from_f64_rounds_half_away_from_zero() {
    // 2^-21 is exactly half of one raw unit - an exact tie.
    let half_unit = EPSILON_F64 / 2.0;
    assert_eq!(Mibi::from_f64(half_unit), Mibi::EPSILON);
    assert_eq!(
        Mibi::from_f64(-half_unit),
        Mibi::from_f64(0.0).saturating_sub(Mibi::EPSILON)
    );
}

// === constants ===

#[test]
fn max_is_greater_than_min() {
    assert!(Mibi::MAX > Mibi::MIN);
}

#[test]
fn epsilon_is_smallest_positive_step() {
    let zero = Mibi::from_f64(0.0);
    assert!(zero.saturating_add(Mibi::EPSILON) > zero);
}

// === ADDITION ===

#[test]
fn saturating_add_intermediary_values() {
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(2.0).saturating_add(Mibi::from_f64(3.5))
        ),
        "5.5"
    );
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(-2.0).saturating_add(Mibi::from_f64(3.5))
        ),
        "1.5"
    );
}

#[test]
fn saturating_add_zero_identity() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(Mibi::MAX.saturating_add(zero), Mibi::MAX);
    assert_eq!(Mibi::MIN.saturating_add(zero), Mibi::MIN);
}

#[test]
fn saturating_add_max_plus_min_is_negative_epsilon() {
    // i64::MAX + i64::MIN == -1 exactly, no overflow.
    let result = Mibi::MAX.saturating_add(Mibi::MIN);
    assert_eq!(result, Mibi::from_f64(0.0).saturating_sub(Mibi::EPSILON));
}

#[test]
fn saturating_add_saturates_at_max() {
    assert_eq!(Mibi::MAX.saturating_add(Mibi::EPSILON), Mibi::MAX);
    assert_eq!(Mibi::MAX.saturating_add(Mibi::MAX), Mibi::MAX);
}

#[test]
fn saturating_add_saturates_at_min() {
    assert_eq!(Mibi::MIN.saturating_add(Mibi::MIN), Mibi::MIN);
}

#[test]
fn saturating_add_assign_matches_saturating_add() {
    let mut a = Mibi::from_f64(2.0);
    a.saturating_add_assign(Mibi::from_f64(3.5));
    assert_eq!(a, Mibi::from_f64(2.0).saturating_add(Mibi::from_f64(3.5)));

    let mut max = Mibi::MAX;
    max.saturating_add_assign(Mibi::EPSILON);
    assert_eq!(max, Mibi::MAX);
}

#[test]
fn strict_add_intermediary_values() {
    assert_eq!(
        format!("{}", Mibi::from_f64(2.0).strict_add(Mibi::from_f64(3.5))),
        "5.5"
    );
}

#[test]
#[should_panic]
fn strict_add_panics_on_overflow() {
    let _ = Mibi::MAX.strict_add(Mibi::EPSILON);
}

#[test]
#[should_panic]
fn strict_add_panics_on_underflow() {
    let _ = Mibi::MIN.strict_add(Mibi::MIN);
}

#[test]
fn checked_add_intermediary_values() {
    assert_eq!(
        Mibi::from_f64(2.0).checked_add(Mibi::from_f64(3.5)),
        Some(Mibi::from_f64(5.5))
    );
}

#[test]
fn checked_add_zero() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(zero.checked_add(zero), Some(zero));
}

#[test]
fn checked_add_none_on_overflow() {
    assert_eq!(Mibi::MAX.checked_add(Mibi::EPSILON), None);
    assert_eq!(Mibi::MIN.checked_add(Mibi::MIN), None);
}

#[test]
fn checked_add_some_at_exact_boundary() {
    // MAX + (-EPSILON) must not spuriously report overflow at the boundary.
    let neg_epsilon = Mibi::from_f64(0.0).saturating_sub(Mibi::EPSILON);
    assert!(Mibi::MAX.checked_add(neg_epsilon).is_some());
}

// === SUBTRACTION ===

#[test]
fn saturating_sub_intermediary_values() {
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(5.5).saturating_sub(Mibi::from_f64(2.0))
        ),
        "3.5"
    );
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(2.0).saturating_sub(Mibi::from_f64(5.5))
        ),
        "-3.5"
    );
}

#[test]
fn saturating_sub_zero_identity() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(Mibi::MAX.saturating_sub(zero), Mibi::MAX);
    assert_eq!(zero.saturating_sub(zero), zero);
}

#[test]
fn saturating_sub_saturates_at_min() {
    assert_eq!(Mibi::MIN.saturating_sub(Mibi::EPSILON), Mibi::MIN);
    assert_eq!(Mibi::MIN.saturating_sub(Mibi::MAX), Mibi::MIN);
}

#[test]
fn saturating_sub_saturates_at_max() {
    assert_eq!(Mibi::MAX.saturating_sub(Mibi::MIN), Mibi::MAX);
}

#[test]
fn saturating_sub_assign_matches_saturating_sub() {
    let mut a = Mibi::from_f64(5.5);
    a.saturating_sub_assign(Mibi::from_f64(2.0));
    assert_eq!(a, Mibi::from_f64(5.5).saturating_sub(Mibi::from_f64(2.0)));

    let mut min = Mibi::MIN;
    min.saturating_sub_assign(Mibi::EPSILON);
    assert_eq!(min, Mibi::MIN);
}

#[test]
fn strict_sub_intermediary_values() {
    assert_eq!(
        format!("{}", Mibi::from_f64(5.5).strict_sub(Mibi::from_f64(2.0))),
        "3.5"
    );
}

#[test]
#[should_panic]
fn strict_sub_panics_on_underflow() {
    let _ = Mibi::MIN.strict_sub(Mibi::EPSILON);
}

#[test]
#[should_panic]
fn strict_sub_panics_on_overflow() {
    let _ = Mibi::MAX.strict_sub(Mibi::MIN);
}

#[test]
fn checked_sub_intermediary_values() {
    assert_eq!(
        Mibi::from_f64(5.5).checked_sub(Mibi::from_f64(2.0)),
        Some(Mibi::from_f64(3.5))
    );
}

#[test]
fn checked_sub_zero() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(zero.checked_sub(zero), Some(zero));
}

#[test]
fn checked_sub_none_on_underflow() {
    assert_eq!(Mibi::MIN.checked_sub(Mibi::EPSILON), None);
    assert_eq!(Mibi::MAX.checked_sub(Mibi::MIN), None);
}

// === MULTIPLICATION ===

#[test]
fn saturating_mul_intermediary_values() {
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(2.0).saturating_mul(Mibi::from_f64(3.0))
        ),
        "6"
    );
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(-2.0).saturating_mul(Mibi::from_f64(3.0))
        ),
        "-6"
    );
    assert_eq!(
        format!(
            "{}",
            Mibi::from_f64(2.5).saturating_mul(Mibi::from_f64(2.0))
        ),
        "5"
    );
}

#[test]
fn saturating_mul_zero() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(Mibi::MAX.saturating_mul(zero), zero);
    assert_eq!(zero.saturating_mul(zero), zero);
}

#[test]
fn saturating_mul_identity() {
    let one = Mibi::from_f64(1.0);
    assert_eq!(Mibi::MAX.saturating_mul(one), Mibi::MAX);
    assert_eq!(Mibi::MIN.saturating_mul(one), Mibi::MIN);
}

#[test]
fn saturating_mul_saturates_positive_overflow() {
    assert_eq!(Mibi::MAX.saturating_mul(Mibi::MAX), Mibi::MAX);
    assert_eq!(Mibi::MIN.saturating_mul(Mibi::MIN), Mibi::MAX);
}

#[test]
fn saturating_mul_saturates_negative_overflow() {
    assert_eq!(Mibi::MAX.saturating_mul(Mibi::MIN), Mibi::MIN);
}

#[test]
fn saturating_mul_assign_matches_saturating_mul() {
    let mut a = Mibi::from_f64(2.0);
    a.saturating_mul_assign(Mibi::from_f64(3.0));
    assert_eq!(a, Mibi::from_f64(2.0).saturating_mul(Mibi::from_f64(3.0)));

    let mut max = Mibi::MAX;
    max.saturating_mul_assign(Mibi::MAX);
    assert_eq!(max, Mibi::MAX);
}

#[test]
fn strict_mul_intermediary_values() {
    assert_eq!(
        format!("{}", Mibi::from_f64(2.0).strict_mul(Mibi::from_f64(3.0))),
        "6"
    );
}

#[test]
#[should_panic]
fn strict_mul_panics_on_overflow() {
    let _ = Mibi::MAX.strict_mul(Mibi::MAX);
}

#[test]
fn checked_mul_intermediary_values() {
    assert_eq!(
        Mibi::from_f64(2.0).checked_mul(Mibi::from_f64(3.0)),
        Some(Mibi::from_f64(6.0))
    );
}

#[test]
fn checked_mul_zero() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(Mibi::MAX.checked_mul(zero), Some(zero));
}

#[test]
fn checked_mul_none_on_overflow() {
    assert_eq!(Mibi::MAX.checked_mul(Mibi::MAX), None);
    assert_eq!(Mibi::MIN.checked_mul(Mibi::MIN), None);
}

#[test]
fn checked_mul_some_at_exact_max_boundary() {
    // Regression test: MAX * 1.0 is a legitimate, non-overflowing value.
    let one = Mibi::from_f64(1.0);
    assert_eq!(Mibi::MAX.checked_mul(one), Some(Mibi::MAX));
    assert_eq!(Mibi::MIN.checked_mul(one), Some(Mibi::MIN));
}

// === SQUARE ROOT ===

#[test]
fn checked_sqrt_zero() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(zero.checked_sqrt(), Some(zero));
}

#[test]
fn checked_sqrt_perfect_squares() {
    assert_eq!(
        Mibi::from_f64(4.0).checked_sqrt(),
        Some(Mibi::from_f64(2.0))
    );
    assert_eq!(
        Mibi::from_f64(9.0).checked_sqrt(),
        Some(Mibi::from_f64(3.0))
    );
    assert_eq!(
        Mibi::from_f64(0.25).checked_sqrt(),
        Some(Mibi::from_f64(0.5))
    );
}

#[test]
fn checked_sqrt_intermediary_value_is_floor_of_true_root() {
    // 2.0 isn't a perfect square, so the result should be the largest r
    // such that r*r <= 2.0, and the next raw unit up should overshoot it.
    let value = Mibi::from_f64(2.0);
    let root = value.checked_sqrt().unwrap();
    assert!(root.saturating_mul(root) <= value);
    let next = root.saturating_add(Mibi::EPSILON);
    assert!(next.saturating_mul(next) > value);
}

#[test]
fn checked_sqrt_of_max_squares_back_to_at_most_max() {
    let root = Mibi::MAX.checked_sqrt().unwrap();
    assert!(root > Mibi::from_f64(0.0));
    assert!(root.saturating_mul(root) <= Mibi::MAX);
    let next = root.saturating_add(Mibi::EPSILON);
    // The next raw unit up must genuinely overflow i64 when squared, not just
    // saturate to MAX - checked_mul (unlike saturating_mul) reports that as None.
    assert!(next.checked_mul(next).is_none());
}

#[test]
fn checked_sqrt_none_for_negative_values() {
    assert_eq!(Mibi::MIN.checked_sqrt(), None);
    assert_eq!(Mibi::from_f64(-4.0).checked_sqrt(), None);
    assert_eq!(
        Mibi::from_f64(0.0)
            .saturating_sub(Mibi::EPSILON)
            .checked_sqrt(),
        None
    );
}

#[test]
fn strict_sqrt_perfect_square() {
    assert_eq!(Mibi::from_f64(4.0).strict_sqrt(), Mibi::from_f64(2.0));
}

#[test]
#[should_panic]
fn strict_sqrt_panics_on_negative() {
    let _ = Mibi::from_f64(-4.0).strict_sqrt();
}

#[test]
#[should_panic]
fn strict_sqrt_panics_on_min() {
    let _ = Mibi::MIN.strict_sqrt();
}

#[test]
fn strict_sqrt_assign_matches_strict_sqrt() {
    let mut a = Mibi::from_f64(4.0);
    a.strict_sqrt_assign();
    assert_eq!(a, Mibi::from_f64(2.0));

    let mut zero = Mibi::from_f64(0.0);
    zero.strict_sqrt_assign();
    assert_eq!(zero, Mibi::from_f64(0.0));
}

#[test]
#[should_panic]
fn strict_sqrt_assign_panics_on_negative() {
    let mut a = Mibi::from_f64(-4.0);
    a.strict_sqrt_assign();
}

#[test]
#[should_panic]
fn strict_sqrt_assign_panics_on_min() {
    let mut a = Mibi::MIN;
    a.strict_sqrt_assign();
}

// === From<Mibi> for f64 ===

#[test]
fn f64_from_mibi_roundtrips_intermediary_values() {
    assert_eq!(f64::from(Mibi::from_f64(0.0)), 0.0);
    assert_eq!(f64::from(Mibi::from_f64(2.5)), 2.5);
    assert_eq!(f64::from(Mibi::from_f64(-2.5)), -2.5);
}

// === Debug / Display ===

#[test]
fn debug_and_display_match_for_intermediary_values() {
    let value = Mibi::from_f64(-3.75);
    assert_eq!(format!("{:?}", value), format!("{}", value));
    assert_eq!(format!("{}", value), "-3.75");
}

#[test]
fn debug_and_display_zero() {
    let zero = Mibi::from_f64(0.0);
    assert_eq!(format!("{}", zero), "0");
    assert_eq!(format!("{:?}", zero), "0");
}

mod ops_tests {
    use nabi::Mibi;

    #[test]
    fn add_matches_saturating_add() {
        let a = Mibi::from_f64(2.0);
        let b = Mibi::from_f64(3.5);
        assert_eq!(a + b, a.saturating_add(b));
        assert_eq!(Mibi::MAX + Mibi::EPSILON, Mibi::MAX);
    }

    #[test]
    fn sub_matches_saturating_sub() {
        let a = Mibi::from_f64(5.5);
        let b = Mibi::from_f64(2.0);
        assert_eq!(a - b, a.saturating_sub(b));
        assert_eq!(Mibi::MIN - Mibi::EPSILON, Mibi::MIN);
    }

    #[test]
    fn mul_matches_saturating_mul() {
        let a = Mibi::from_f64(2.0);
        let b = Mibi::from_f64(3.0);
        assert_eq!(a * b, a.saturating_mul(b));
        assert_eq!(Mibi::MAX * Mibi::MAX, Mibi::MAX);
    }

    #[test]
    fn add_assign_matches_saturating_add_assign() {
        let mut a = Mibi::from_f64(2.0);
        let mut b = a;
        a += Mibi::from_f64(3.5);
        b.saturating_add_assign(Mibi::from_f64(3.5));
        assert_eq!(a, b);
    }

    #[test]
    fn sub_assign_matches_saturating_sub_assign() {
        let mut a = Mibi::from_f64(5.5);
        let mut b = a;
        a -= Mibi::from_f64(2.0);
        b.saturating_sub_assign(Mibi::from_f64(2.0));
        assert_eq!(a, b);
    }

    #[test]
    fn mul_assign_matches_saturating_mul_assign() {
        let mut a = Mibi::from_f64(2.0);
        let mut b = a;
        a *= Mibi::from_f64(3.0);
        b.saturating_mul_assign(Mibi::from_f64(3.0));
        assert_eq!(a, b);
    }

    #[test]
    fn zero_is_identity_for_add_and_mul() {
        let zero = Mibi::from_f64(0.0);
        let one = Mibi::from_f64(1.0);
        assert_eq!(Mibi::MAX + zero, Mibi::MAX);
        assert_eq!(Mibi::MAX * one, Mibi::MAX);
    }
}
