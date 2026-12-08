use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinMode {
    Input,
    Output,
    InputPullup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinState {
    Low,
    High,
}

#[derive(Debug, Clone)]
pub enum SimulationEvent {
    PinStateChanged { pin: u8, state: PinState },
    PwmChanged { pin: u8, duty: u8 },
    ServoAngleChanged { pin: u8, angle: f32 },
    BrownoutTriggered { total_ma: u32 },
    SerialOutput { text: String },
}

#[derive(Debug, Clone)]
pub struct PinInfo {
    pub mode: PinMode,
    pub state: PinState,
    pub pwm_duty: u8,
    pub analog_in: u16,
    pub current_ma: u32,
}

impl Default for PinInfo {
    fn default() -> Self {
        Self {
            mode: PinMode::Input,
            state: PinState::Low,
            pwm_duty: 0,
            analog_in: 0,
            current_ma: 0,
        }
    }
}

pub struct VirtualMcu {
    pub pins: [PinInfo; 20],
    pub total_ma: u32,
    pub is_browned_out: bool,
    pub start_time: Instant,
    pub serial_buffer: Vec<String>,
    pub serial_line_acc: String,
    pub pending_events: Vec<SimulationEvent>,
}

impl VirtualMcu {
    pub fn new() -> Self {
        Self {
            pins: std::array::from_fn(|_| PinInfo::default()),
            total_ma: 0,
            is_browned_out: false,
            start_time: Instant::now(),
            serial_buffer: Vec::new(),
            serial_line_acc: String::new(),
            pending_events: Vec::new(),
        }
    }

    pub fn emit(&mut self, evt: SimulationEvent) {
        self.pending_events.push(evt);
    }

    pub fn drain_events(&mut self) -> Vec<SimulationEvent> {
        std::mem::take(&mut self.pending_events)
    }

    pub fn millis(&self) -> u32 {
        self.start_time.elapsed().as_millis() as u32
    }

    pub fn pin_mode(&mut self, pin: u8, mode: PinMode) {
        if let Some(p) = self.pins.get_mut(pin as usize) {
            p.mode = mode;
            if mode == PinMode::InputPullup {
                p.state = PinState::High;
            }
        }
    }

    pub fn digital_write(&mut self, pin: u8, state: PinState) {
        if self.is_browned_out {
            return;
        }
        if let Some(p) = self.pins.get_mut(pin as usize) {
            p.state = state;
            p.pwm_duty = 0;
            self.emit(SimulationEvent::PinStateChanged { pin, state });
        }
    }

    pub fn digital_read(&self, pin: u8) -> PinState {
        self.pins
            .get(pin as usize)
            .map(|p| p.state)
            .unwrap_or(PinState::Low)
    }

    pub fn analog_write(&mut self, pin: u8, duty: u8) {
        if self.is_browned_out {
            return;
        }
        if let Some(p) = self.pins.get_mut(pin as usize) {
            p.pwm_duty = duty;
            p.state = if duty > 0 {
                PinState::High
            } else {
                PinState::Low
            };
            self.emit(SimulationEvent::PwmChanged { pin, duty });
        }
    }

    pub fn analog_read(&self, pin: u8) -> u16 {
        self.pins
            .get(pin as usize)
            .map(|p| p.analog_in)
            .unwrap_or(0)
    }

    pub fn set_analog_input(&mut self, pin: u8, val: u16) {
        if let Some(p) = self.pins.get_mut(pin as usize) {
            p.analog_in = val.min(1023);
        }
    }

    pub fn servo_write(&mut self, pin: u8, angle: f32) {
        if self.is_browned_out {
            return;
        }
        let clamped = angle.clamp(0.0, 180.0);
        let duty = ((clamped / 180.0) * 255.0).round() as u8;
        if let Some(p) = self.pins.get_mut(pin as usize) {
            p.pwm_duty = duty;
            p.state = PinState::High;
        }
        self.emit(SimulationEvent::ServoAngleChanged {
            pin,
            angle: clamped,
        });
    }

    pub fn update_pin_current(&mut self, pin: u8, ma: u32) {
        if let Some(p) = self.pins.get_mut(pin as usize) {
            p.current_ma = ma;
        }
        self.total_ma = self.pins.iter().map(|p| p.current_ma).sum();
        if self.total_ma > 200 && !self.is_browned_out {
            self.is_browned_out = true;
            let total = self.total_ma;
            self.emit(SimulationEvent::BrownoutTriggered { total_ma: total });
        }
    }

    pub fn write_serial(&mut self, s: &str) {
        self.serial_line_acc.push_str(s);
        while let Some(pos) = self.serial_line_acc.find('\n') {
            let line = self.serial_line_acc[..pos]
                .trim_end_matches('\r')
                .to_string();
            self.serial_line_acc.drain(..=pos);
            self.serial_buffer.push(line.clone());
            if self.serial_buffer.len() > 100 {
                self.serial_buffer.remove(0);
            }
            self.emit(SimulationEvent::SerialOutput { text: line });
        }
    }
}
