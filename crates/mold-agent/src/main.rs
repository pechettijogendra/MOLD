//! mold-agent CLI — run the agent against a demo app.
//!
//! Example:
//!   mold-agent --goal "make the frame red" --app demo

use clap::Parser;
use mold_agent::{AgentRunner, MockAgent};
use mold_host::FakeAdapter;
use std::process;

#[derive(Debug, Parser)]
#[command(name = "mold-agent")]
#[command(about = "AI agent that edits running software.")]
struct Cli {
    /// Goal for the agent to achieve (e.g. "make the frame red").
    #[arg(long)]
    goal: String,

    /// App ID to operate on (default: demo).
    #[arg(long, default_value = "demo")]
    app: String,
}

fn main() {
    let cli = Cli::parse();
    let agent = MockAgent;
    let runner = AgentRunner::new(agent);
    let mut host = FakeAdapter::new();

    match runner.run(&mut host, &cli.goal, &cli.app) {
        Ok(results) => {
            for r in results {
                match r {
                    mold_core::ApplyResult::Ok { addr } => println!("applied {addr}"),
                    mold_core::ApplyResult::Skipped { addr, reason } => {
                        println!("skipped {addr}: {reason}")
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("mold-agent: {e}");
            process::exit(1);
        }
    }
}
