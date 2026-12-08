pub mod circuit;
pub mod components;
pub mod core;
pub mod ffi;

use circuit::{CircuitSpec, ComponentKind};
use components::{
    PhysicsResult, VirtualButton, VirtualLed, VirtualPotentiometer, VirtualServo,
};
use core::{PinState, SimulationEvent, VirtualMcu};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;

#[derive(Clone, Copy)]
pub enum ComponentRef {
    Led(usize),
    Button(usize),
    Pot(usize),
    Servo(usize),
}

pub struct SimState {
    pub mcu: VirtualMcu,
    pub leds: Vec<VirtualLed>,
    pub buttons: Vec<VirtualButton>,
    pub pots: Vec<VirtualPotentiometer>,
    pub servos: Vec<VirtualServo>,
    /// Preserves declaration order from circuit.spec for indexed HUD/3D layout
    pub order: Vec<ComponentRef>,
    pub last_warning: Option<String>,
    pub spec: CircuitSpec,
}

impl SimState {
    pub fn from_spec(spec: CircuitSpec) -> Self {
        let mut leds = Vec::new();
        let mut buttons = Vec::new();
        let mut pots = Vec::new();
        let mut servos = Vec::new();
        let mut order = Vec::new();

        for comp in &spec.components {
            match comp.kind {
                ComponentKind::Led => {
                    order.push(ComponentRef::Led(leds.len()));
                    leds.push(VirtualLed::new(
                        comp.name.clone(),
                        comp.pins[0],
                        comp.resistor_ohms,
                    ));
                }
                ComponentKind::Button => {
                    order.push(ComponentRef::Button(buttons.len()));
                    buttons.push(VirtualButton::new(comp.name.clone(), comp.pins[0]));
                }
                ComponentKind::Potentiometer => {
                    order.push(ComponentRef::Pot(pots.len()));
                    pots.push(VirtualPotentiometer::new(comp.name.clone(), comp.pins[0]));
                }
                ComponentKind::Servo => {
                    order.push(ComponentRef::Servo(servos.len()));
                    servos.push(VirtualServo::new(comp.name.clone(), comp.pins[0]));
                }
                ComponentKind::Other => {}
            }
        }

        Self {
            mcu: VirtualMcu::new(),
            leds,
            buttons,
            pots,
            servos,
            order,
            last_warning: None,
            spec,
        }
    }

    pub fn reset(&mut self) {
        let spec = self.spec.clone();
        *self = Self::from_spec(spec);
    }

    /// Re-evaluates components whenever a pin changes
    pub fn on_mcu_event(&mut self, evt: &SimulationEvent) {
        match evt {
            SimulationEvent::PinStateChanged { pin, state } => {
                for led in &mut self.leds {
                    if led.pin == *pin {
                        match led.evaluate(*state, 0) {
                            PhysicsResult::BurnedOut { reason } => {
                                self.last_warning = Some(reason);
                                self.mcu.update_pin_current(*pin, 0);
                            }
                            PhysicsResult::Nominal { current_draw_ma } => {
                                self.mcu.update_pin_current(*pin, current_draw_ma);
                            }
                        }
                    }
                }
            }
            SimulationEvent::PwmChanged { pin, duty } => {
                for led in &mut self.leds {
                    if led.pin == *pin {
                        match led.evaluate(PinState::High, *duty) {
                            PhysicsResult::BurnedOut { reason } => {
                                self.last_warning = Some(reason);
                                self.mcu.update_pin_current(*pin, 0);
                            }
                            PhysicsResult::Nominal { current_draw_ma } => {
                                self.mcu.update_pin_current(*pin, current_draw_ma);
                            }
                        }
                    }
                }
                for servo in &mut self.servos {
                    if servo.pin == *pin {
                        servo.update_from_pwm(*duty);
                    }
                }
            }
            SimulationEvent::ServoAngleChanged { pin, angle } => {
                for servo in &mut self.servos {
                    if servo.pin == *pin {
                        servo.set_angle(*angle);
                    }
                }
            }
            SimulationEvent::BrownoutTriggered { total_ma } => {
                self.last_warning = Some(format!(
                    "BROWNOUT! Drawn: {}mA (Exceeded 200mA ATmega328P thermal budget).",
                    total_ma
                ));
            }
            SimulationEvent::SerialOutput { .. } => {}
        }
    }
}

lazy_static::lazy_static! {
    pub static ref GLOBAL_SIM: Arc<Mutex<Option<SimState>>> = Arc::new(Mutex::new(None));
    pub static ref FIRMWARE_RUNNING: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    pub static ref RESET_REQUESTED: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
}

pub fn start_firmware_thread(circuit_path: &str) -> Result<(), String> {
    let spec = CircuitSpec::load_from_file(circuit_path)?;
    let sim = SimState::from_spec(spec);
    *GLOBAL_SIM.lock().unwrap() = Some(sim);
    FIRMWARE_RUNNING.store(true, Ordering::SeqCst);

    thread::Builder::new()
        .name("sparkbench-mcu".into())
        .spawn(|| {
            unsafe {
                ffi::setup();
            }
            while FIRMWARE_RUNNING.load(Ordering::Relaxed) {
                if RESET_REQUESTED.swap(false, Ordering::SeqCst) {
                    if let Ok(mut g) = GLOBAL_SIM.lock() {
                        if let Some(sim) = g.as_mut() {
                            sim.reset();
                        }
                    }
                    unsafe {
                        ffi::setup();
                    }
                }
                unsafe {
                    ffi::loop_sketch();
                }
            }
        })
        .map_err(|e| e.to_string())?;

    Ok(())
}
