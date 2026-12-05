//! Checks register fields and values against the datasheet.

use qmc5883p_registers::*;

/// Checks the power-on values of the registers.
#[test]
fn defaults() {
    assert_eq!(u8::from(ChipId::new()), 0x80);
    assert_eq!(u8::from(Control1::new()), 0x00);
    assert_eq!(u8::from(Control2::new()), 0x00);
}

/// Checks the register values of the application examples of the datasheet (section 7).
#[test]
fn datasheet_examples() {
    let normal = Control1::new()
        .with_mode(Mode::Normal)
        .with_odr(OutputDataRate::Hz200)
        .with_osr1(OverSampleRatio::Osr8)
        .with_osr2(DownSamplingRate::Dsr8);
    assert_eq!(u8::from(normal), 0xCD);
    assert_eq!(Control1::from(0xC3).mode(), Mode::Continuous);
    assert_eq!(Control1::from(0x03).osr1(), OverSampleRatio::Osr8);

    let range = Control2::new()
        .with_rng(Range::Gauss8)
        .with_set_reset(SetResetMode::SetAndReset);
    assert_eq!(u8::from(range), 0x08);
    assert_eq!(u8::from(Control2::new().with_self_test(true)), 0x40);
    assert_eq!(u8::from(Control2::new().with_soft_rst(true)), 0x80);
}

/// Checks the bit positions of the status flags.
#[test]
fn status_layout() {
    let status = Status::from(0b10);
    assert!(status.ovfl() && !status.drdy());
    assert!(Status::from(0b01).drdy());
}

/// Checks that every two-bit field type round-trips through its bits.
#[test]
fn field_types_round_trip() {
    for bits in 0..4 {
        assert_eq!(Mode::from_bits(bits).into_bits(), bits);
        assert_eq!(OutputDataRate::from_bits(bits).into_bits(), bits);
        assert_eq!(OverSampleRatio::from_bits(bits).into_bits(), bits);
        assert_eq!(DownSamplingRate::from_bits(bits).into_bits(), bits);
        assert_eq!(Range::from_bits(bits).into_bits(), bits);
    }

    assert_eq!(SetResetMode::from_bits(0b11), SetResetMode::Off);
    assert_eq!(SetResetMode::from_bits(0b01), SetResetMode::SetOnly);
}

/// Checks the derived values of the field types.
#[test]
fn derived_values() {
    assert_eq!(OutputDataRate::Hz50.hz(), 50);
    assert_eq!(Range::Gauss8.lsb_per_gauss(), 3750);
}

/// Checks the register addresses of the datasheet (section 9).
#[test]
fn addresses() {
    assert_eq!(RegisterAddress::CHIP_ID.addr(), 0x00);
    assert_eq!(RegisterAddress::XOUT_L.addr(), 0x01);
    assert_eq!(RegisterAddress::ZOUT_H.addr(), 0x06);
    assert_eq!(RegisterAddress::STATUS.addr(), 0x09);
    assert_eq!(RegisterAddress::CONTROL_1.addr(), 0x0A);
    assert_eq!(RegisterAddress::CONTROL_2.addr(), 0x0B);
    assert_eq!(RegisterAddress::AXIS_SIGN.addr(), 0x29);
}
