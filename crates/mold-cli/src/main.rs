//! mold-cli — the mold command line.
//!
//! M2/M3/M4 verbs: list, inspect, read, set, apply, record, agent, snapshot, diff, capability, mcp.
//! On Windows uses the real UI Automation adapter; other platforms use FakeAdapter.
//! The "demo" app always uses FakeAdapter (in-process test app).

#![deny(unused)]

use clap::Parser;
use mold_agent::{AgentRunner, MockAgent};
use mold_core::{Address, Edit, Recipe, Snapshot, Value};
use mold_host::{HostError, Introspector};
use mold_mcp::MoldService;
use rmcp::ServiceExt;
use std::fs;
use std::path::PathBuf;

#[cfg(target_os = "windows")]
use mold_host::{FakeAdapter, windows::RealWindowsAdapter};
#[cfg(not(target_os = "windows"))]
use mold_host::FakeAdapter;

#[derive(Debug, clap::Parser)]
#[command(name = "mold")]
#[command(about = "Running software as a live material.", long_about = None)]
enum Cli {
    /// List discoverable apps.
    List,
    /// Inspect an app and print its tissue as JSON.
    Inspect {
        app: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Read one property of an element.
    Read {
        app: String,
        addr: String,
        key: String,
    },
    /// Set one property on an element.
    Set {
        app: String,
        addr: String,
        key: String,
        value: String,
    },
    /// Apply a recipe JSON file to the host.
    Apply {
        recipe: PathBuf,
    },
    /// Record a deterministic example recipe.
    Record {
        app: String,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Run the AI agent against an app (uses MockAgent offline).
    Agent {
        /// Goal for the agent to achieve (e.g. "make the frame red").
        #[arg(long)]
        goal: String,
        /// App ID to operate on (default: demo).
        #[arg(long, default_value = "demo")]
        app: String,
    },
    /// Capture a tissue snapshot to a JSON file.
    Snapshot {
        app: String,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Diff two snapshot JSON files and print changes.
    Diff {
        left: PathBuf,
        right: PathBuf,
    },
    /// Show capability policy for an app.
    Capability {
        app: String,
    },
    /// Start the MCP server on stdio.
    Mcp,
}

fn parse_address(s: &str) -> Result<Address, String> {
    let (app_id, rest) = if let Some(rest) = s.strip_prefix("demo://") {
        ("demo", rest)
    } else if let Some(rest) = s.strip_prefix("app://") {
        ("app", rest)
    } else {
        return Err(format!("invalid address: {s} (expected app://path/to/elem)"));
    };
    let path: Vec<String> = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split('/').map(|p| p.to_string()).collect()
    };
    let mut addr = Address::root(app_id);
    for p in path {
        addr = addr.child(p);
    }
    Ok(addr)
}

fn main() {
    let cli = Cli::parse();

    match cli {
        Cli::Mcp => {
            run_mcp();
            return;
        }
        Cli::Agent { goal, app } => {
            let agent = MockAgent;
            let runner = AgentRunner::new(agent);
            let mut host = FakeAdapter::new();
            let results = runner.run(&mut host, &goal, &app).unwrap_or_else(|e| {
                eprintln!("mold-agent: {e}");
                std::process::exit(1);
            });
            for r in results {
                match r {
                    mold_core::ApplyResult::Ok { addr } => println!("applied {addr}"),
                    mold_core::ApplyResult::Skipped { addr, reason } => {
                        println!("skipped {addr}: {reason}")
                    }
                }
            }
            return;
        }
        Cli::Snapshot { app, out } => {
            let mut host = host_for_app(&app);
            let tissue = host.read_tissue(&app).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            let snap = Snapshot::new(&app, tissue);
            let json = serde_json::to_string_pretty(&snap).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            fs::write(&out, &json).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            println!("wrote {}", out.display());
            return;
        }
        Cli::Diff { left, right } => {
            let left_text = fs::read_to_string(&left).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            let right_text = fs::read_to_string(&right).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            let left_snap: Snapshot = serde_json::from_str(&left_text).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            let right_snap: Snapshot = serde_json::from_str(&right_text).unwrap_or_else(|e| {
                eprintln!("mold: {e}");
                std::process::exit(1);
            });
            let changes = mold_core::diff(&left_snap.tissue, &right_snap.tissue);
            if changes.is_empty() {
                println!("no differences");
            } else {
                for (addr, kind) in changes {
                    println!("{kind:?} {addr}");
                }
            }
            return;
        }
        _ => {}
    }

    let app = match &cli {
        Cli::Inspect { app, .. } => Some(app.as_str()),
        Cli::Read { app, .. } => Some(app.as_str()),
        Cli::Set { app, .. } => Some(app.as_str()),
        Cli::Apply { .. } => None,
        Cli::Record { app, .. } => Some(app.as_str()),
        Cli::Capability { app, .. } => Some(app.as_str()),
        _ => None,
    };

    let mut host: Box<dyn Introspector + Send> = match app {
        Some(a) => host_for_app(a),
        None => make_host(),
    };

    if let Err(e) = run(&mut *host, cli) {
        eprintln!("mold: {e}");
        std::process::exit(1);
    }
}

#[cfg(target_os = "windows")]
fn make_host() -> Box<dyn Introspector + Send> {
    match RealWindowsAdapter::new() {
        Ok(h) => Box::new(h) as Box<dyn Introspector + Send>,
        Err(_) => {
            eprintln!("mold: warning: UI Automation unavailable, falling back to FakeAdapter");
            Box::new(mold_host::FakeAdapter::new()) as Box<dyn Introspector + Send>
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn make_host() -> Box<dyn Introspector + Send> {
    Box::new(mold_host::FakeAdapter::new())
}

/// Returns FakeAdapter for the "demo" app, otherwise the real platform adapter.
fn host_for_app(app: &str) -> Box<dyn Introspector + Send> {
    if app == "demo" {
        Box::new(FakeAdapter::new())
    } else {
        make_host()
    }
}

fn run(host: &mut dyn Introspector, cli: Cli) -> Result<(), HostError> {
    match cli {
        Cli::List => {
            for app in host.enumerate_apps()? {
                println!("{app}");
            }
        }
        Cli::Inspect { app, out } => {
            let tissue = host.read_tissue(&app)?;
            let json = serde_json::to_string_pretty(&tissue)
                .map_err(|e| HostError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;
            match out {
                Some(path) => fs::write(path, &json)?,
                None => println!("{json}"),
            }
        }
        Cli::Read { app: _, addr, key } => {
            let addr = parse_address(&addr).map_err(|e| HostError::AccessDenied(e))?;
            let el = host.read_element(&addr)?;
            match el.properties.get(&key) {
                Some(v) => println!("{v:?}"),
                None => println!("null"),
            }
        }
        Cli::Set { app: _, addr, key, value } => {
            let addr = parse_address(&addr).map_err(|e| HostError::AccessDenied(e))?;
            let val = parse_value(&value);
            host.apply_edit(&Edit::Set { addr, key, value: val })?;
            println!("ok");
        }
        Cli::Apply { recipe } => {
            let text = fs::read_to_string(&recipe).map_err(|e| HostError::Io(e))?;
            let recipe: Recipe =
                serde_json::from_str(&text).map_err(|e| HostError::AccessDenied(e.to_string()))?;
            let mut tissue = host.read_tissue(&recipe.target_app)?;
            let results = recipe.apply(&mut tissue);
            for r in &results {
                match r {
                    mold_core::ApplyResult::Ok { addr } => println!("applied {addr}"),
                    mold_core::ApplyResult::Skipped { addr, reason } => {
                        println!("skipped {addr}: {reason}")
                    }
                }
            }
        }
        Cli::Record { app, out } => {
            let mut recipe = Recipe::new("rec-001", "paint frame red", &app);
            let root = Address::root(if app == "demo" { "demo" } else { "app" });
            let frame = root.clone().child("canvas").child("frame-1");
            recipe.push(Edit::Set {
                addr: frame,
                key: "fill".into(),
                value: Value::Color([255, 0, 0, 255]),
            });
            let json = serde_json::to_string_pretty(&recipe)
                .map_err(|e| HostError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;
            fs::write(&out, &json)?;
            println!("wrote {}", out.display());
        }
        Cli::Agent { .. } => unreachable!("handled in main"),
        Cli::Snapshot { .. } => unreachable!("handled in main"),
        Cli::Diff { .. } => unreachable!("handled in main"),
        Cli::Capability { app } => {
            let caps = host.capabilities(&app)?;
            println!("capabilities for {app}:");
            for cap in caps {
                println!("  - {cap:?}");
            }
        }
        Cli::Mcp => unreachable!("handled above"),
    }
    Ok(())
}

fn run_mcp() {
    let host: Box<dyn mold_host::Introspector + Send> = make_host();
    let service = MoldService::new(host);
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async {
        let transport = rmcp::transport::stdio();
        if let Err(e) = service.serve(transport).await {
            eprintln!("mold mcp: {e}");
            std::process::exit(1);
        }
    });
}

fn parse_value(s: &str) -> Value {
    if let Some(rest) = s.strip_prefix('#') {
        let bytes = hex_decode(rest);
        Value::Color([bytes[0], bytes[1], bytes[2], 255])
    } else if let Ok(n) = s.parse::<f64>() {
        Value::Num(n)
    } else if s == "true" || s == "false" {
        Value::Bool(s == "true")
    } else {
        Value::Str(s.into())
    }
}

fn hex_decode(s: &str) -> [u8; 3] {
    let b = u32::from_str_radix(s, 16).unwrap_or(0);
    [((b >> 16) & 0xff) as u8, ((b >> 8) & 0xff) as u8, (b & 0xff) as u8]
}
