use pest::Parser;
use pest_derive::Parser;
use std::fs;

#[derive(Parser)]
#[grammar = "mcu/circuit.pest"]
struct CircuitParser;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentKind {
    Led,
    Button,
    Potentiometer,
    Servo,
    Other,
}

#[derive(Debug, Clone)]
pub struct ComponentSpec {
    pub kind: ComponentKind,
    pub name: String,
    pub pins: Vec<u8>,
    pub resistor_ohms: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct CircuitSpec {
    pub components: Vec<ComponentSpec>,
}

fn parse_pin(s: &str) -> Result<u8, String> {
    if let Some(rest) = s.strip_prefix('A') {
        let idx: u8 = rest.parse().map_err(|_| format!("Invalid analog pin: {s}"))?;
        Ok(14 + idx)
    } else if let Some(rest) = s.strip_prefix('D') {
        rest.parse::<u8>()
            .map_err(|_| format!("Invalid digital pin: {s}"))
    } else {
        s.parse::<u8>()
            .map_err(|_| format!("Invalid pin number: {s}"))
    }
}

fn parse_resistor(s: &str) -> Result<u32, String> {
    let trimmed = s.trim_end_matches('R');
    trimmed
        .parse::<u32>()
        .map_err(|_| format!("Invalid resistor value: {s}"))
}

impl CircuitSpec {
    pub fn load_from_file(path: &str) -> Result<Self, String> {
        let content =
            fs::read_to_string(path).map_err(|e| format!("Failed to read {path}: {e}"))?;
        Self::parse(&content)
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        let pairs = CircuitParser::parse(Rule::file, input)
            .map_err(|e| format!("Circuit parse error:\n{e}"))?;
        let mut components = Vec::new();

        for pair in pairs {
            if pair.as_rule() == Rule::file {
                for stmt in pair.into_inner() {
                    if stmt.as_rule() != Rule::statement {
                        continue;
                    }
                    let inner = stmt.into_inner().next().unwrap();
                    match inner.as_rule() {
                        Rule::led_stmt => {
                            let mut parts = inner.into_inner();
                            let name = parts.next().unwrap().as_str().to_string();
                            let pin = parse_pin(parts.next().unwrap().as_str())?;
                            let resistor_ohms = match parts.next() {
                                Some(r) => Some(parse_resistor(r.as_str())?),
                                None => None,
                            };
                            components.push(ComponentSpec {
                                kind: ComponentKind::Led,
                                name,
                                pins: vec![pin],
                                resistor_ohms,
                            });
                        }
                        Rule::button_stmt => {
                            let mut parts = inner.into_inner();
                            let name = parts.next().unwrap().as_str().to_string();
                            let pin = parse_pin(parts.next().unwrap().as_str())?;
                            components.push(ComponentSpec {
                                kind: ComponentKind::Button,
                                name,
                                pins: vec![pin],
                                resistor_ohms: None,
                            });
                        }
                        Rule::pot_stmt => {
                            let mut parts = inner.into_inner();
                            let name = parts.next().unwrap().as_str().to_string();
                            let pin = parse_pin(parts.next().unwrap().as_str())?;
                            components.push(ComponentSpec {
                                kind: ComponentKind::Potentiometer,
                                name,
                                pins: vec![pin],
                                resistor_ohms: None,
                            });
                        }
                        Rule::servo_stmt => {
                            let mut parts = inner.into_inner();
                            let name = parts.next().unwrap().as_str().to_string();
                            let pin = parse_pin(parts.next().unwrap().as_str())?;
                            components.push(ComponentSpec {
                                kind: ComponentKind::Servo,
                                name,
                                pins: vec![pin],
                                resistor_ohms: None,
                            });
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(Self { components })
    }
}
