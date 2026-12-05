//! Property tests of the sample path: the burst decode against `i16::from_le_bytes`, and the
//! conversion to gauss and microtesla for every range.

use core::cell::RefCell;
use proptest::prelude::*;
use qmc5883p_ng::{Config, MagneticField, Mode, Qmc5883p, Range};
use qmc5883p_sim::{FakeI2c, Qmc5883pModel};

/// The largest field of the ±30 G range, in milligauss.
const LIMIT: i32 = 30_000;

/// Returns any field range.
fn range() -> impl Strategy<Value = Range> {
    prop_oneof![
        Just(Range::Gauss30),
        Just(Range::Gauss12),
        Just(Range::Gauss8),
        Just(Range::Gauss2),
    ]
}

proptest! {
    /// Every burst decodes into the little-endian words in register order.
    #[test]
    fn burst_decodes_little_endian_words(bytes in any::<[u8; MagneticField::LEN]>()) {
        let field = MagneticField::from_le_bytes(&bytes);

        prop_assert_eq!(field.x, i16::from_le_bytes([bytes[0], bytes[1]]));
        prop_assert_eq!(field.y, i16::from_le_bytes([bytes[2], bytes[3]]));
        prop_assert_eq!(field.z, i16::from_le_bytes([bytes[4], bytes[5]]));
    }

    /// The units agree: 1 G is 100 µT, within the rounding of `f32`.
    #[test]
    fn microtesla_is_100_times_gauss(x in any::<i16>(), y in any::<i16>(), z in any::<i16>(), range in range()) {
        let field = MagneticField::new(x, y, z);
        let gauss = field.gauss(range);
        let microtesla = field.microtesla(range);

        for (g, ut) in gauss.into_iter().zip(microtesla) {
            prop_assert!((g * 100.0 - ut).abs() <= ut.abs() * 1e-5 + 1e-3);
        }
    }

    /// A field inside the range reads back as the model computes it: in ±30 G, one LSB is
    /// one milligauss.
    #[test]
    fn model_field_reads_back_in_the_widest_range(x in -LIMIT..=LIMIT, y in -LIMIT..=LIMIT, z in -LIMIT..=LIMIT) {
        let model = RefCell::new(Qmc5883pModel::new());
        model.borrow_mut().set_field(x, y, z);
        let mut mag = Qmc5883p::new(FakeI2c::new(&model));
        mag.configure(Config {
            mode: Mode::Single,
            range: Range::Gauss30,
            ..Config::default()
        })
        .unwrap();

        let field = mag.read_magnetic_field().unwrap();
        prop_assert_eq!(
            [i32::from(field.x), i32::from(field.y), i32::from(field.z)],
            [x, y, z]
        );
    }
}
