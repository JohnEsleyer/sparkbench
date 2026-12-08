use clap::{Parser, Subcommand};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Parser)]
#[command(
    name = "sparkbench",
    version,
    about = "SparkBench — 3D Virtual Arduino Workbench CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build sparkbench.wasm and pre-compile the native host
    Setup {
        /// Optional path to the Ube compiler repository to verify/rebuild `ube`
        #[arg(long)]
        ube_repo: Option<PathBuf>,
    },
    /// Create a new SparkBench circuit + sketch project
    Init {
        /// Project directory name
        name: String,
    },
    /// Compile sketch.cpp + launch SparkBench on a project directory or built-in circuit
    Start {
        /// Project directory (containing sketch.cpp & circuit.spec) or built-in circuit name
        #[arg(default_value = ".")]
        target: String,

        /// Build host in optimized release mode
        #[arg(long)]
        release: bool,

        /// Disable VSync in the 3D host
        #[arg(long)]
        no_vsync: bool,

        /// Target FPS (when VSync is disabled)
        #[arg(long)]
        fps: Option<u32>,
    },
    /// List all built-in example circuits
    List,
    /// Validate Ube frontend, circuit.spec, and C++ sketch syntax
    Check {
        /// Project directory or built-in circuit name
        #[arg(default_value = ".")]
        target: String,
    },
    /// Check installed toolchains and SparkBench paths
    Doctor,
}

fn find_sparkbench_home() -> Result<PathBuf, String> {
    if let Ok(val) = env::var("SPARKBENCH_HOME") {
        let p = PathBuf::from(val);
        if p.join("host/Cargo.toml").exists() {
            return Ok(p);
        }
    }

    if let Ok(mut cur) = env::current_dir() {
        loop {
            if cur.join("host/Cargo.toml").exists() && cur.join("app/main.ube").exists() {
                return Ok(cur);
            }
            if !cur.pop() {
                break;
            }
        }
    }

    if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        let p = PathBuf::from(xdg).join("sparkbench");
        if p.join("host/Cargo.toml").exists() {
            return Ok(p);
        }
    }
    if let Ok(home) = env::var("HOME") {
        let p = PathBuf::from(home).join(".local/share/sparkbench");
        if p.join("host/Cargo.toml").exists() {
            return Ok(p);
        }
    }

    Err("Could not locate SparkBench runtime directory. Set SPARKBENCH_HOME or run ./install.sh.".into())
}

fn find_ube_bin(home: &Path) -> String {
    if let Ok(b) = env::var("UBE_BIN") {
        return b;
    }
    if let Some(parent) = home.parent() {
        let local = parent.join("bin/ube");
        if local.exists() {
            return local.to_string_lossy().into_owned();
        }
    }
    "ube".to_string()
}

fn find_cxx() -> Option<&'static str> {
    for cc in ["g++", "clang++", "c++"] {
        if Command::new(cc)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Some(cc);
        }
    }
    None
}

fn build_wasm(home: &Path) -> Result<PathBuf, String> {
    let wasm_out = home.join("sparkbench.wasm");
    let app_dir = home.join("app");
    let ube = find_ube_bin(home);

    println!("Building SparkBench WASI 0.2 guest ({})...", ube);
    let out = Command::new(&ube)
        .current_dir(&app_dir)
        .args(["build", "main.ube", "--target=wasi2", "-o", "../sparkbench.wasm"])
        .output()
        .map_err(|e| format!("Failed to invoke '{}': {}", ube, e))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(format!(
            "Failed to build sparkbench.wasm:\n{}{}\n\
             Hint: Ensure your `ube` compiler registers `ube:hardware/mcu@0.2.0` in pkg/targets/wasi2/component.go.",
            stdout, stderr
        ));
    }
    Ok(wasm_out)
}

fn resolve_circuit(home: &Path, target: &str) -> Result<(PathBuf, PathBuf), String> {
    let candidate = PathBuf::from(target);
    if candidate.join("sketch.cpp").exists() && candidate.join("circuit.spec").exists() {
        return Ok((
            fs::canonicalize(candidate.join("sketch.cpp")).map_err(|e| e.to_string())?,
            fs::canonicalize(candidate.join("circuit.spec")).map_err(|e| e.to_string())?,
        ));
    }

    let circuits_dir = home.join("circuits");
    let direct = circuits_dir.join(target);
    if direct.join("sketch.cpp").exists() && direct.join("circuit.spec").exists() {
        return Ok((direct.join("sketch.cpp"), direct.join("circuit.spec")));
    }

    if let Ok(entries) = fs::read_dir(&circuits_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(target) {
                let p = entry.path();
                if p.join("sketch.cpp").exists() && p.join("circuit.spec").exists() {
                    return Ok((p.join("sketch.cpp"), p.join("circuit.spec")));
                }
            }
        }
    }

    Err(format!(
        "Could not find sketch.cpp & circuit.spec in '{}' or built-in circuits/.\nRun `sparkbench list` to see built-in circuits.",
        target
    ))
}

fn cmd_setup(home: &Path, ube_repo: Option<PathBuf>) -> Result<(), String> {
    if let Some(repo) = ube_repo {
        println!("Rebuilding `ube` from {}...", repo.display());
        let st = Command::new("go")
            .current_dir(&repo)
            .args(["build", "-o", "bin/ube", "./cmd/ube"])
            .status()
            .map_err(|e| format!("Failed to run `go build`: {}", e))?;
        if !st.success() {
            return Err("`go build` for ube failed.".into());
        }
    }

    let wasm = build_wasm(home)?;
    println!("Built {}", wasm.display());

    let default_sketch = home.join("circuits/default/sketch.cpp");
    println!("Pre-building sparkbench-host (release)...");
    let st = Command::new("cargo")
        .env("SKETCH_PATH", &default_sketch)
        .args([
            "build",
            "--release",
            "--manifest-path",
            &home.join("host/Cargo.toml").to_string_lossy(),
        ])
        .status()
        .map_err(|e| format!("Failed to invoke cargo: {}", e))?;
    if !st.success() {
        return Err("Host build failed.".into());
    }

    println!("SparkBench setup complete.");
    Ok(())
}

fn cmd_init(name: &str) -> Result<(), String> {
    let dir = Path::new(name);
    if dir.exists() {
        return Err(format!("Directory '{}' already exists.", name));
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;

    fs::write(
        dir.join("circuit.spec"),
        "LED StatusLed ON D13 WITH 220R\nBUTTON ActionBtn ON D2\n",
    )
    .map_err(|e| e.to_string())?;

    fs::write(
        dir.join("sketch.cpp"),
        r#"#include "Arduino.h"

const int LED_PIN = 13;
const int BTN_PIN = 2;

void setup() {
    Serial.begin(9600);
    pinMode(LED_PIN, OUTPUT);
    pinMode(BTN_PIN, INPUT_PULLUP);
    Serial.println("SparkBench project ready! Press [SPACE] to toggle.");
}

void loop() {
    int btn = digitalRead(BTN_PIN);
    if (btn == LOW) {
        digitalWrite(LED_PIN, HIGH);
    } else {
        digitalWrite(LED_PIN, LOW);
    }
    delay(40);
}
"#,
    )
    .map_err(|e| e.to_string())?;

    fs::write(
        dir.join("sparkbench.toml"),
        format!("[project]\nname = \"{}\"\nversion = \"0.1.0\"\n", name),
    )
    .map_err(|e| e.to_string())?;

    println!("Created SparkBench project in '{}/'", name);
    println!("Next steps:\n  cd {}\n  sparkbench start .", name);
    Ok(())
}

fn cmd_start(
    home: &Path,
    target: &str,
    release: bool,
    no_vsync: bool,
    fps: Option<u32>,
) -> Result<(), String> {
    let (sketch_path, circuit_path) = resolve_circuit(home, target)?;
    let wasm_path = home.join("sparkbench.wasm");
    if !wasm_path.exists() {
        build_wasm(home)?;
    }

    println!("Firmware : {}", sketch_path.display());
    println!("Circuit  : {}", circuit_path.display());

    let mut cmd = Command::new("cargo");
    cmd.env("SKETCH_PATH", &sketch_path)
        .env("GROOT_PROJECT", "sparkbench")
        .env("GROOT_WIDTH", "1440")
        .env("GROOT_HEIGHT", "840");

    if !release {
        cmd.env("GROOT_MODE", "debug");
    } else {
        cmd.env("GROOT_MODE", "release");
    }
    if no_vsync {
        cmd.env("GROOT_VSYNC", "false");
    }
    if let Some(f) = fps {
        cmd.env("GROOT_FPS", f.to_string());
    }

    cmd.arg("run");
    if release {
        cmd.arg("--release");
    }
    cmd.args([
        "--manifest-path",
        &home.join("host/Cargo.toml").to_string_lossy(),
        "--",
        &wasm_path.to_string_lossy(),
        "--circuit",
        &circuit_path.to_string_lossy(),
    ]);

    let st = cmd.status().map_err(|e| format!("Failed to launch host: {}", e))?;
    if !st.success() {
        return Err("SparkBench exited with a non-zero status.".into());
    }
    Ok(())
}

fn cmd_list(home: &Path) -> Result<(), String> {
    let circuits_dir = home.join("circuits");
    let mut names = Vec::new();
    for entry in fs::read_dir(&circuits_dir).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("circuit.spec").exists() {
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    names.sort();
    println!("Available built-in circuits:");
    for n in names {
        println!("  - {}", n);
    }
    println!("\nRun with: sparkbench start <name>");
    Ok(())
}

fn cmd_check(home: &Path, target: &str) -> Result<(), String> {
    let (sketch_path, circuit_path) = resolve_circuit(home, target)?;
    let ube = find_ube_bin(home);

    println!("Checking Ube workbench (app/main.ube)...");
    let st = Command::new(&ube)
        .current_dir(home.join("app"))
        .args(["check", "main.ube"])
        .status()
        .map_err(|e| format!("Failed to run '{}': {}", ube, e))?;
    if !st.success() {
        return Err("Ube typecheck failed.".into());
    }

    if let Some(cxx) = find_cxx() {
        println!("Checking C++ firmware syntax ({})...", sketch_path.display());
        let st = Command::new(cxx)
            .args([
                "-fsyntax-only",
                "-I",
                &home.join("include").to_string_lossy(),
                &sketch_path.to_string_lossy(),
            ])
            .status()
            .map_err(|e| e.to_string())?;
        if !st.success() {
            return Err("C++ firmware syntax check failed.".into());
        }
    }

    println!("Circuit spec found at {}", circuit_path.display());
    println!("All checks passed.");
    Ok(())
}

fn cmd_doctor(home: &Path) {
    println!("SparkBench Doctor");
    println!("  SPARKBENCH_HOME : {}", home.display());
    let ube = find_ube_bin(home);
    let ube_ver = Command::new(&ube).arg("version").output();
    match ube_ver {
        Ok(o) if o.status.success() => {
            println!("  ube             : {} ({})", ube, String::from_utf8_lossy(&o.stdout).trim());
        }
        _ => println!("  ube             : NOT FOUND ({})", ube),
    }
    println!(
        "  C++ compiler    : {}",
        find_cxx().unwrap_or("NOT FOUND (install g++ or clang++)")
    );
    println!(
        "  sparkbench.wasm : {}",
        if home.join("sparkbench.wasm").exists() {
            "OK"
        } else {
            "MISSING (run `sparkbench setup`)"
        }
    );
}

fn main() {
    let cli = Cli::parse();
    let res = match find_sparkbench_home() {
        Ok(home) => match cli.command {
            Commands::Setup { ube_repo } => cmd_setup(&home, ube_repo),
            Commands::Init { name } => cmd_init(&name),
            Commands::Start { target, release, no_vsync, fps } => {
                cmd_start(&home, &target, release, no_vsync, fps)
            }
            Commands::List => cmd_list(&home),
            Commands::Check { target } => cmd_check(&home, &target),
            Commands::Doctor => {
                cmd_doctor(&home);
                Ok(())
            }
        },
        Err(e) => Err(e),
    };

    if let Err(e) = res {
        eprintln!("sparkbench error: {}", e);
        std::process::exit(1);
    }
}
