use super::core::{PinMode, PinState};
use super::{FIRMWARE_RUNNING, GLOBAL_SIM, RESET_REQUESTED};
use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

extern "C" {
    pub fn setup();
    #[link_name = "loop"]
    pub fn loop_sketch();
}

fn process_events(sim: &mut super::SimState) {
    let events = sim.mcu.drain_events();
    for evt in events {
        sim.on_mcu_event(&evt);
    }
}

#[no_mangle]
pub extern "C" fn crabboard_pin_mode(pin: u8, mode: u8) {
    if let Ok(mut g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_mut() {
            let m = match mode {
                1 => PinMode::Output,
                2 => PinMode::InputPullup,
                _ => PinMode::Input,
            };
            sim.mcu.pin_mode(pin, m);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_digital_write(pin: u8, val: u8) {
    if let Ok(mut g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_mut() {
            let state = if val == 0 {
                PinState::Low
            } else {
                PinState::High
            };
            sim.mcu.digital_write(pin, state);
            process_events(sim);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_digital_read(pin: u8) -> c_int {
    if let Ok(g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_ref() {
            return match sim.mcu.digital_read(pin) {
                PinState::High => 1,
                PinState::Low => 0,
            };
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn crabboard_analog_read(pin: u8) -> c_int {
    if let Ok(g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_ref() {
            return sim.mcu.analog_read(pin) as c_int;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn crabboard_analog_write(pin: u8, val: c_int) {
    if let Ok(mut g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_mut() {
            let duty = val.clamp(0, 255) as u8;
            sim.mcu.analog_write(pin, duty);
            process_events(sim);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_servo_write(pin: u8, angle: c_int) {
    if let Ok(mut g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_mut() {
            sim.mcu.servo_write(pin, angle as f32);
            process_events(sim);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_millis() -> u32 {
    if let Ok(g) = GLOBAL_SIM.lock() {
        if let Some(sim) = g.as_ref() {
            return sim.mcu.millis();
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn crabboard_serial_print(s: *const c_char) {
    if s.is_null() {
        return;
    }
    let c_str = unsafe { CStr::from_ptr(s) };
    if let Ok(text) = c_str.to_str() {
        if let Ok(mut g) = GLOBAL_SIM.lock() {
            if let Some(sim) = g.as_mut() {
                sim.mcu.write_serial(text);
                process_events(sim);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_delay(ms: u32) {
    let mut remaining = ms;
    while remaining > 0 {
        if !FIRMWARE_RUNNING.load(Ordering::Relaxed)
            || RESET_REQUESTED.load(Ordering::Relaxed)
        {
            break;
        }
        let slice = remaining.min(10);
        thread::sleep(Duration::from_millis(slice as u64));
        remaining -= slice;
    }
}
