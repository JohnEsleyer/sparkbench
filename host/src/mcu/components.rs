use super::core::PinState;

#[derive(Debug, Clone)]
pub enum PhysicsResult {
    Nominal { current_draw_ma: u32 },
    BurnedOut { reason: String },
}

#[derive(Debug, Clone)]
pub struct VirtualLed {
    pub name: String,
    pub pin: u8,
    pub resistor_ohms: Option<u32>,
    pub is_lit: bool,
    pub is_burned_out: bool,
    pub duty_cycle: u8,
}

impl VirtualLed {
    pub fn new(name: String, pin: u8, resistor_ohms: Option<u32>) -> Self {
        Self {
            name,
            pin,
            resistor_ohms,
            is_lit: false,
            is_burned_out: false,
            duty_cycle: 0,
        }
    }

    pub fn evaluate(&mut self, state: PinState, pwm_duty: u8) -> PhysicsResult {
        if self.is_burned_out {
            self.is_lit = false;
            self.duty_cycle = 0;
            return PhysicsResult::Nominal { current_draw_ma: 0 };
        }

        let effective_duty = if pwm_duty > 0 {
            pwm_duty
        } else if state == PinState::High {
            255
        } else {
            0
        };

        if effective_duty == 0 {
            self.is_lit = false;
            self.duty_cycle = 0;
            return PhysicsResult::Nominal { current_draw_ma: 0 };
        }

        // Check resistor: without a resistor (or < 100 ohm), LED draws excessive current and burns out!
        match self.resistor_ohms {
            None | Some(0) => {
                self.is_burned_out = true;
                self.is_lit = false;
                self.duty_cycle = 0;
                PhysicsResult::BurnedOut {
                    reason: format!(
                        "MAGIC SMOKE! LED '{}' on D{} burned out (no current-limiting resistor).",
                        self.name, self.pin
                    ),
                }
            }
            Some(ohms) if ohms < 68 => {
                self.is_burned_out = true;
                self.is_lit = false;
                self.duty_cycle = 0;
                PhysicsResult::BurnedOut {
                    reason: format!(
                        "MAGIC SMOKE! LED '{}' on D{} burned out ({}R resistor too small).",
                        self.name, self.pin, ohms
                    ),
                }
            }
            Some(ohms) => {
                // I = (5.0V - 2.0V) / R
                let ma = ((3000.0 / ohms as f32) * (effective_duty as f32 / 255.0)).round() as u32;
                self.is_lit = true;
                self.duty_cycle = effective_duty;
                PhysicsResult::Nominal {
                    current_draw_ma: ma.max(1),
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct VirtualButton {
    pub name: String,
    pub pin: u8,
    pub is_pressed: bool,
}

impl VirtualButton {
    pub fn new(name: String, pin: u8) -> Self {
        Self {
            name,
            pin,
            is_pressed: false,
        }
    }

    pub fn toggle(&mut self) -> PinState {
        self.is_pressed = !self.is_pressed;
        if self.is_pressed {
            PinState::Low
        } else {
            PinState::High
        }
    }
}

#[derive(Debug, Clone)]
pub struct VirtualPotentiometer {
    pub name: String,
    pub pin: u8,
    pub wiper_pos: f32,
}

impl VirtualPotentiometer {
    pub fn new(name: String, pin: u8) -> Self {
        Self {
            name,
            pin,
            wiper_pos: 0.5,
        }
    }

    pub fn set_wiper(&mut self, pos: f32) {
        self.wiper_pos = pos.clamp(0.0, 1.0);
    }

    pub fn adc_value(&self) -> u16 {
        (self.wiper_pos * 1023.0).round() as u16
    }
}

#[derive(Debug, Clone)]
pub struct VirtualServo {
    pub name: String,
    pub pin: u8,
    pub angle_deg: f32,
}

impl VirtualServo {
    pub fn new(name: String, pin: u8) -> Self {
        Self {
            name,
            pin,
            angle_deg: 90.0,
        }
    }

    pub fn update_from_pwm(&mut self, duty: u8) {
        self.angle_deg = (duty as f32 / 255.0) * 180.0;
    }

    pub fn set_angle(&mut self, angle: f32) {
        self.angle_deg = angle.clamp(0.0, 180.0);
    }
}
