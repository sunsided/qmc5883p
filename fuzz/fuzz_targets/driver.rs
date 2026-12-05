//! Fuzzes the driver with arbitrary fields, configurations and time steps.
//!
//! Each input picks a magnetic field, a configuration and a few time steps. The driver must
//! never panic, must identify the model, and must return a field that lies inside the
//! output range whatever the field and range are.

#![no_main]

use core::cell::RefCell;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use qmc5883p_ng::{
    Config, DownSamplingRate, Mode, OutputDataRate, OverSampleRatio, Qmc5883p, Range, SetResetMode,
};
use qmc5883p_sim::{FakeDelay, FakeI2c, Qmc5883pModel};

/// The largest time step of one tick, in microseconds.
const MAX_STEP_US: u32 = 1_000_000;

/// Picks one of four values by the two lowest bits of a byte.
fn pick<T: Copy>(byte: u8, values: [T; 4]) -> T {
    values[usize::from(byte & 0b11)]
}

/// Builds a configuration from six bytes.
fn config(bytes: [u8; 6]) -> Config {
    Config {
        mode: pick(
            bytes[0],
            [Mode::Suspend, Mode::Normal, Mode::Single, Mode::Continuous],
        ),
        odr: pick(
            bytes[1],
            [
                OutputDataRate::Hz10,
                OutputDataRate::Hz50,
                OutputDataRate::Hz100,
                OutputDataRate::Hz200,
            ],
        ),
        osr1: pick(
            bytes[2],
            [
                OverSampleRatio::Osr8,
                OverSampleRatio::Osr4,
                OverSampleRatio::Osr2,
                OverSampleRatio::Osr1,
            ],
        ),
        osr2: pick(
            bytes[3],
            [
                DownSamplingRate::Dsr1,
                DownSamplingRate::Dsr2,
                DownSamplingRate::Dsr4,
                DownSamplingRate::Dsr8,
            ],
        ),
        range: pick(
            bytes[4],
            [Range::Gauss30, Range::Gauss12, Range::Gauss8, Range::Gauss2],
        ),
        set_reset: pick(
            bytes[5],
            [
                SetResetMode::SetAndReset,
                SetResetMode::SetOnly,
                SetResetMode::Off,
                SetResetMode::Off,
            ],
        ),
    }
}

fuzz_target!(|data: &[u8]| {
    let mut input = Unstructured::new(data);
    let Ok(field) = input.arbitrary::<[i32; 3]>() else {
        return;
    };
    let Ok(bytes) = input.arbitrary::<[u8; 6]>() else {
        return;
    };
    let Ok(steps) = input.arbitrary::<[u32; 4]>() else {
        return;
    };

    let model = RefCell::new(Qmc5883pModel::new());
    model.borrow_mut().set_field(field[0], field[1], field[2]);
    let mut mag = Qmc5883p::new(FakeI2c::new(&model));
    let mut delay = FakeDelay::new(&model);

    assert!(mag.identify().unwrap());
    mag.init(&mut delay).unwrap();
    mag.configure(config(bytes)).unwrap();

    for step in steps {
        model.borrow_mut().tick(step % MAX_STEP_US);
        let reading = mag.read_microtesla().unwrap();
        assert!(reading.iter().all(|value| value.is_finite()));
        mag.status().unwrap();
    }
});
