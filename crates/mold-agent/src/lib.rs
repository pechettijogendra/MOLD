//! mold-agent — AI agent that plans and executes edits on running software.
//!
//! The agent observes the tissue graph (the live model of a running app),
//! plans edits to achieve a user goal, and executes them through the host.
//!
//! Two backends:
//! - `MockAgent` — deterministic, works offline with no API keys. Good for
//!   demos and testing.
//! - `RemoteAgent` — calls an OpenAI-compatible chat completions API.
//!   Requires an API key (wired up in M3.5).

use mold_core::{Address, Edit, Tissue, Value};
use mold_host::{HostError, Introspector};
use serde::{Deserialize, Serialize};

/// Configuration for the agent backend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub provider: AgentProvider,
    pub model: String,
    pub api_key: Option<String>,
    pub api_base: Option<String>,
}

/// Which AI backend the agent uses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AgentProvider {
    /// Deterministic mock — no network, no API key, works offline.
    Mock,
    /// Remote OpenAI-compatible LLM (GPT, Claude via proxy, local llama.cpp, etc.).
    Remote,
    /// Local Candle model (planned for M4).
    LocalCandle,
}

/// One step of the agent loop: what the agent decided and why.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStep {
    pub goal: String,
    pub reasoning: String,
    pub edits: Vec<Edit>,
}

/// The agent trait: observe tissue, produce edits.
pub trait Agent: Send + Sync {
    fn plan(&self, goal: &str, tissue: &Tissue) -> Result<AgentStep, HostError>;
}

/// Deterministic mock agent.
///
/// Recognizes keywords in the goal and produces corresponding edits.
/// No model download, no API key, no network — runs instantly.
#[derive(Debug, Default)]
pub struct MockAgent;

impl Agent for MockAgent {
    fn plan(&self, goal: &str, _tissue: &Tissue) -> Result<AgentStep, HostError> {
        let lower = goal.to_lowercase();
        let mut edits = Vec::new();
        let reasoning;

        // Address of the demo frame used by M1/M2 tests.
        let frame_addr = Address::root("demo").child("canvas").child("frame-1");

        if lower.contains("red") {
            reasoning = "User wants the frame red. Setting fill to red on the canvas frame.".to_string();
            edits.push(Edit::Set {
                addr: frame_addr.clone(),
                key: "fill".into(),
                value: Value::Color([255, 0, 0, 255]),
            });
        } else if lower.contains("blue") {
            reasoning = "User wants the frame blue. Setting fill to blue on the canvas frame.".to_string();
            edits.push(Edit::Set {
                addr: frame_addr.clone(),
                key: "fill".into(),
                value: Value::Color([0, 0, 255, 255]),
            });
        } else if lower.contains("green") {
            reasoning = "User wants the frame green. Setting fill to green on the canvas frame.".to_string();
            edits.push(Edit::Set {
                addr: frame_addr.clone(),
                key: "fill".into(),
                value: Value::Color([0, 255, 0, 255]),
            });
        } else if lower.contains("click") || lower.contains("invoke") {
            reasoning = "User wants to click the frame. Invoking the canvas frame.".to_string();
            edits.push(Edit::Invoke {
                addr: frame_addr.clone(),
                action: "click".into(),
                args: Vec::new(),
            });
        } else {
            reasoning = "No recognized action in the goal. No edits produced."
                .to_string();
        }

        Ok(AgentStep {
            goal: goal.to_string(),
            reasoning,
            edits,
        })
    }
}

/// Remote agent: calls an OpenAI-compatible chat completions API.
///
/// Sends the user goal + a JSON summary of the tissue to the model,
/// parses the response for tool calls, and converts them into `Edit`s.
///
/// Full JSON tool-call parser lands in M3.5; this stub returns
/// `NotImplemented` for now.
pub struct RemoteAgent {
    pub api_base: String,
    pub api_key: String,
    pub model: String,
}

impl RemoteAgent {
    pub fn new(api_base: String, api_key: String, model: String) -> Result<Self, HostError> {
        Ok(Self {
            api_base,
            api_key,
            model,
        })
    }
}

impl Agent for RemoteAgent {
    fn plan(&self, _goal: &str, _tissue: &Tissue) -> Result<AgentStep, HostError> {
        Err(HostError::NotImplemented)
    }
}

/// Agent runner: plans edits with the agent, then executes them on the host.
pub struct AgentRunner<A: Agent> {
    agent: A,
}

impl<A: Agent> AgentRunner<A> {
    pub fn new(agent: A) -> Self {
        Self { agent }
    }

    /// Observe the app's tissue, ask the agent for edits, apply them.
    /// Returns one result per edit.
    pub fn run(
        &self,
        host: &mut dyn Introspector,
        goal: &str,
        app_id: &str,
    ) -> Result<Vec<mold_core::ApplyResult>, HostError> {
        let tissue = host.read_tissue(app_id)?;
        let step = self.agent.plan(goal, &tissue)?;

        let mut results = Vec::with_capacity(step.edits.len());
        for edit in &step.edits {
            host.apply_edit(edit)?;
            // apply_edit returns HostResult<()>, wrap into ApplyResult for the caller
            results.push(mold_core::ApplyResult::Ok {
                addr: edit.addr().clone(),
            });
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mold_host::FakeAdapter;

    #[test]
    fn mock_agent_red_goal() {
        let agent = MockAgent;
        let tissue = Tissue::new();
        let step = agent.plan("make the frame red", &tissue).unwrap();
        assert!(!step.edits.is_empty());
        assert!(step.reasoning.to_lowercase().contains("red"));
    }

    #[test]
    fn mock_agent_blue_goal() {
        let agent = MockAgent;
        let tissue = Tissue::new();
        let step = agent.plan("set frame to blue", &tissue).unwrap();
        assert!(!step.edits.is_empty());
        assert!(step.reasoning.to_lowercase().contains("blue"));
    }

    #[test]
    fn mock_agent_click_goal() {
        let agent = MockAgent;
        let tissue = Tissue::new();
        let step = agent.plan("click the frame", &tissue).unwrap();
        assert!(!step.edits.is_empty());
        assert!(step.reasoning.to_lowercase().contains("click"));
    }

    #[test]
    fn mock_agent_unknown_goal() {
        let agent = MockAgent;
        let tissue = Tissue::new();
        let step = agent.plan("do something weird", &tissue).unwrap();
        assert!(step.edits.is_empty());
    }

    #[test]
    fn runner_executes_edits() {
        let agent = MockAgent;
        let runner = AgentRunner::new(agent);
        let mut host = FakeAdapter::new();
        let results = runner.run(&mut host, "make the frame red", "demo").unwrap();
        assert_eq!(results.len(), 1);
        match &results[0] {
            mold_core::ApplyResult::Ok { addr } => {
                assert_eq!(addr, &Address::root("demo").child("canvas").child("frame-1"))
            }
            _ => panic!("expected Ok"),
        }
    }
}
