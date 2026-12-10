//! Agents that have connected (spec features/mcp/connection.md §Přehled
//! agentů). Only for display: who may connect is decided by the pipe.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::i18n::{tr, tr_args};
use crate::store::{State, change_state, state_path};

/// How many agents are kept.
const KEPT: usize = 10;
/// The name comes from a foreign program.
const NAME_CHARS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentClient {
    /// As given in `initialize`.
    pub name: String,
    pub version: String,
    /// Seconds since 1970.
    pub last_seen_at: u64,
}

/// Seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl AgentClient {
    pub fn new(name: &str, version: &str) -> Self {
        let clean = |text: &str| {
            let visible = text.chars().filter(|c| !c.is_control());
            visible.take(NAME_CHARS).collect()
        };
        Self {
            name: clean(name),
            version: clean(version),
            last_seen_at: now(),
        }
    }

    /// Name for the user; an unknown agent keeps its own.
    pub fn display_name(&self) -> &str {
        match self.name.as_str() {
            "claude-ai" | "claude-code" => "Claude",
            "codex-mcp-client" => "ChatGPT/Codex",
            other => other,
        }
    }
}

/// The window only reads the state, the core writes it.
pub fn load() -> Result<Vec<AgentClient>, String> {
    State::load(&state_path()?).map(|state| state.agent_clients)
}

/// How long ago, for the user. Without a time zone database it is simpler
/// and clearer than a date.
pub fn ago(then: u64, now: u64) -> String {
    let minutes = now.saturating_sub(then) / 60;
    match minutes {
        0 => tr("ago-now"),
        1..60 => tr_args("ago-minutes", &[("count", minutes.into())]),
        60..1_440 => tr_args("ago-hours", &[("count", (minutes / 60).into())]),
        _ => tr_args("ago-days", &[("count", (minutes / 1_440).into())]),
    }
}

/// Records an agent that has just connected.
pub fn seen(state_path: &Path, client: AgentClient) -> Result<(), String> {
    change_state(state_path, |state| {
        let clients = &mut state.agent_clients;
        clients.retain(|c| c.name != client.name);
        clients.insert(0, client);
        clients.truncate(KEPT);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_ten_agents_are_kept_once_each() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        for i in 0..12 {
            seen(&path, AgentClient::new(&format!("a{i}"), "1")).unwrap();
        }
        seen(&path, AgentClient::new("a5", "2")).unwrap();
        let clients = State::load(&path).unwrap().agent_clients;
        assert_eq!(clients.len(), 10);
        assert_eq!((&*clients[0].name, &*clients[0].version), ("a5", "2"));
        assert_eq!(clients.iter().filter(|c| c.name == "a5").count(), 1);
    }

    #[test]
    fn foreign_name_is_cleaned_and_known_one_translated() {
        let long = format!("x\n{}", "y".repeat(500));
        assert_eq!(AgentClient::new(&long, "").name.len(), NAME_CHARS);
        assert_eq!(AgentClient::new("claude-ai", "").display_name(), "Claude");
        assert_eq!(AgentClient::new("other", "").display_name(), "other");
    }
}
