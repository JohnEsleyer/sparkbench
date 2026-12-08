# SparkBench

**SparkBench** is a 3D virtual Arduino workbench built on the **Groot** engine (`winit` + `wgpu` + `wasmtime` + Ube) combined with **CrabBoard**'s ATmega328P MCU physics, C++ Arduino FFI, and Pest circuit specification parser.

## Features

- **3D Virtual Workbench**: Arduino Uno PCB, ATmega328P DIP-28 chip, USB housing, virtual breadboard, and live 3D components (LEDs with resistors, push buttons, potentiometers, and sweeping servos).
- **Magic Smoke & Thermal Budget**: Real-time LED current-limiting resistor checks (burns out without a resistor and emits 3D smoke particles) and a 200mA ATmega328P thermal brownout budget.
- **2D Telemetry HUD**:
  - Pin Matrix (`D2`–`D13`, `A0`) showing mode, state, PWM, ADC, and current draw.
  - Live 2D Oscilloscope (`CH1: D13`, `CH2: D9`).
  - Analog Thermal Budget Gauge & heuristic warnings.
  - 9600-baud Serial Monitor.

## Project Structure

```text
sparkbench/
├── Cargo.toml
├── include/Arduino.h          # C++ Arduino shim
├── circuits/                  # Default + 6 example circuits & sketches
├── wit/                       # Groot WIT + ube:hardware/mcu@0.2.0
├── host/                      # Rust native host (wgpu + wasmtime + C++ FFI)
├── pkgs/groot/hardware/       # Ube bindings to ube:hardware/mcu@0.2.0
└── app/                       # SparkBench 3D/2D Ube application
```

## Building & Running

1. Build the Ube guest (`sparkbench.wasm`):

```bash
cd app
ube build main.ube --target=wasi2 -o ../sparkbench.wasm
```

2. Run any circuit scenario by setting `SKETCH_PATH` and `--circuit`:

```bash
# Default blink
SKETCH_PATH=circuits/default/sketch.cpp \
  cargo run --release --manifest-path host/Cargo.toml -- sparkbench.wasm --circuit circuits/default/circuit.spec

# 01 - Magic Smoke Burnout (press [R] to fit a 220R resistor, [X] to reset)
SKETCH_PATH=circuits/01_blink_and_burnout/sketch.cpp \
  cargo run --release --manifest-path host/Cargo.toml -- sparkbench.wasm --circuit circuits/01_blink_and_burnout/circuit.spec

# 03 - Potentiometer PWM Dimmer
SKETCH_PATH=circuits/03_potentiometer_pwm_dimmer/sketch.cpp \
  cargo run --release --manifest-path host/Cargo.toml -- sparkbench.wasm --circuit circuits/03_potentiometer_pwm_dimmer/circuit.spec

# 05 - 200mA Thermal Brownout Cascade
SKETCH_PATH=circuits/05_thermal_brownout_cascade/sketch.cpp \
  cargo run --release --manifest-path host/Cargo.toml -- sparkbench.wasm --circuit circuits/05_thermal_brownout_cascade/circuit.spec

# 06 - Servo Sweep & Telemetry
SKETCH_PATH=circuits/06_servo_sweep_telemetry/sketch.cpp \
  cargo run --release --manifest-path host/Cargo.toml -- sparkbench.wasm --circuit circuits/06_servo_sweep_telemetry/circuit.spec
```

## Controls

| Key | Action |
| --- | --- |
| `W` / `A` / `S` / `D` | Orbit camera |
| `Q` / `E` | Zoom camera in / out |
| `Space` | Toggle button |
| `Left` / `Right` | Adjust potentiometer |
| `R` | Fit 220Ω resistor on component 0 |
| `X` | Reset MCU |
| `Esc` | Quit |
