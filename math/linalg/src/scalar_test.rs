use crate::scalar::f16;

const EPS: f64 = 1e-4;

#[test]
fn test_f16_round_trip_and_arithmetic() {
    let values = [0.0, 1.0, -2.5, 0.25, 3.5, 100.0, -0.125];
    for value in values {
        let half = f16::from_f64(value);
        assert!(
            (half.to_f64() - value).abs() <= EPS * value.abs().max(1.0),
            "round trip {} -> {}",
            value,
            half.to_f64()
        );
    }
    assert_eq!(f16::ZERO.to_bits(), 0);
    assert_eq!(f16::from_bits(0x3c00).to_f64(), 1.0);
    assert_eq!(f16::from_f64(1.0) + f16::from_f64(2.0), f16::from_f64(3.0));
    assert_eq!(f16::from_f64(5.0) - f16::from_f64(2.0), f16::from_f64(3.0));
    assert_eq!(f16::from_f64(2.0) * f16::from_f64(3.0), f16::from_f64(6.0));
    assert_eq!(f16::from_f64(6.0) / f16::from_f64(2.0), f16::from_f64(3.0));
    assert_eq!(-f16::from_f64(2.0), f16::from_f64(-2.0));
    assert!(f16::NAN.is_nan());
    assert!(f16::INFINITY.is_infinite());
    assert!(f16::from_f64(1.0).is_finite());
}
