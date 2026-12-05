//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The bus harnesses run the driver against [`ModelI2c`], a bus whose answers are free
//! (`kani::any()`): every register value, and a bus error on any transfer. A proof therefore
//! covers every device behavior, not one scripted run. The driver has no loops over bus
//! answers, so no unwinding bound is needed.

use crate::self_test::SelfTest;
use crate::{MagneticField, Mode, Qmc5883p, track_range};
use core::hint::black_box;
use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, Operation};
use qmc5883p_registers::{Control2, RegisterAddress};

/// A bus that answers every read with free bytes and may fail any transfer.
struct ModelI2c;

impl ErrorType for ModelI2c {
    type Error = ErrorKind;
}

impl I2c for ModelI2c {
    fn transaction(
        &mut self,
        _address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), ErrorKind> {
        if kani::any() {
            return Err(ErrorKind::Other);
        }

        for operation in operations {
            if let Operation::Read(buffer) = operation {
                for byte in buffer.iter_mut() {
                    *byte = kani::any();
                }
            }
        }

        Ok(())
    }
}

/// Every burst decodes into the little-endian words, in register order.
#[kani::proof]
fn decode_matches_little_endian_words() {
    let bytes: [u8; MagneticField::LEN] = kani::any();
    let field = MagneticField::from_le_bytes(&bytes);

    assert_eq!(field.x, i16::from_le_bytes([bytes[0], bytes[1]]));
    assert_eq!(field.y, i16::from_le_bytes([bytes[2], bytes[3]]));
    assert_eq!(field.z, i16::from_le_bytes([bytes[4], bytes[5]]));
}

/// The self-test differences never overflow, for any two samples.
#[kani::proof]
fn self_test_differences_stay_in_range() {
    let before = MagneticField::new(kani::any(), kani::any(), kani::any());
    let with = MagneticField::new(kani::any(), kani::any(), kani::any());
    let result = SelfTest::from_samples(before, with);

    for difference in result.difference_milligauss {
        assert!((-i32::from(u16::MAX)..=i32::from(u16::MAX)).contains(&difference));
    }
}

/// A write to `CONTROL_2` makes the range known. A write elsewhere keeps what is known.
#[kani::proof]
fn range_tracking() {
    let range = if kani::any() {
        Some(Control2::new().rng())
    } else {
        None
    };
    let bits: u8 = kani::any();

    let control = Control2::from(bits);
    let expected = if control.soft_rst() {
        Control2::new().rng()
    } else {
        control.rng()
    };
    let tracked = track_range(range, RegisterAddress::CONTROL_2.addr(), bits);
    assert_eq!(tracked, Some(expected));

    let other: u8 = kani::any();
    kani::assume(other != RegisterAddress::CONTROL_2.addr());
    assert_eq!(track_range(range, other, bits), range);
}

/// Reads of the identity, the field and the range never panic, for any device behavior.
#[kani::proof]
fn reads_never_panic() {
    let mut mag = Qmc5883p::new(ModelI2c);

    black_box(mag.chip_id());
    black_box(mag.read_magnetic_field());
    black_box(mag.read_microtesla());
    black_box(mag.set_mode(Mode::Continuous));
}
