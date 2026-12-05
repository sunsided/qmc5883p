//! Property tests: the register types convert from any bit pattern, and the field types
//! round-trip through their bits.

use proptest::prelude::*;
use qmc5883p_registers::*;

proptest! {
    /// Every `CONTROL_1` value round-trips: the register has no reserved bits.
    #[test]
    fn control1_round_trips(bits in any::<u8>()) {
        prop_assert_eq!(u8::from(Control1::from(bits)), bits);
    }

    /// Every `AXIS_SIGN` value round-trips: the register holds the whole byte.
    #[test]
    fn axis_sign_round_trips(bits in any::<u8>()) {
        prop_assert_eq!(u8::from(AxisSign::from(bits)), bits);
    }

    /// The fields of `CONTROL_1` hold the value that the builders set.
    #[test]
    fn control1_fields_hold_their_values(bits in 0_u8..4, other in 0_u8..4) {
        let register = Control1::new()
            .with_mode(Mode::from_bits(bits))
            .with_odr(OutputDataRate::from_bits(other));
        prop_assert_eq!(register.mode().into_bits(), bits);
        prop_assert_eq!(register.odr().into_bits(), other);
    }

    /// A field type decodes any byte from its two lowest bits and ignores the rest.
    #[test]
    fn field_types_ignore_the_upper_bits(bits in any::<u8>()) {
        prop_assert_eq!(Range::from_bits(bits).into_bits(), bits & 0b11);
        prop_assert_eq!(Mode::from_bits(bits).into_bits(), bits & 0b11);
    }
}
