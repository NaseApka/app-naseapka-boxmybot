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
        display_name(&self.name)
    }
}

/// Name of a client for the user.
pub fn display_name(name: &str) -> &str {
    {
        match name {
            "claude-ai" => "Claude",
            // The Code tab of Claude Desktop adds the name of the server.
            name if name.starts_with("local-agent-mode-") => "Claude",
            "codex-mcp-client" => "ChatGPT/Codex",
            other => other,
        }
    }
}

/// For the window: one line per name the user sees. Claude Desktop connects
/// twice, for the chat and for the Code tab. The window only reads the state,
/// the core writes it.
pub fn load() -> Result<Vec<AgentClient>, String> {
    State::load(&state_path()?).map(|state| latest_by_display_name(state.agent_clients))
}

fn latest_by_display_name(agents: Vec<AgentClient>) -> Vec<AgentClient> {
    let mut shown: Vec<AgentClient> = Vec::new();
    for agent in agents {
        match shown
            .iter_mut()
            .find(|other| other.display_name() == agent.display_name())
        {
            Some(other) if other.last_seen_at < agent.last_seen_at => *other = agent,
            Some(_) => {}
            None => shown.push(agent),
        }
    }
    shown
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
        let code_tab = AgentClient::new("local-agent-mode-boxmybot", "");
        assert_eq!(code_tab.display_name(), "Claude");
        let codex = AgentClient::new("codex-mcp-client", "");
        assert_eq!(codex.display_name(), "ChatGPT/Codex");
        // Claude Code in a terminal is not covered by the guide.
        for other in ["claude-code", "other"] {
            assert_eq!(AgentClient::new(other, "").display_name(), other);
        }
    }

    #[test]
    fn one_agent_under_two_names_is_shown_once_with_the_last_connection() {
        let seen = |name, at| AgentClient {
            last_seen_at: at,
            ..AgentClient::new(name, "")
        };
        let shown = latest_by_display_name(vec![
            seen("claude-ai", 5),
            seen("other", 1),
            seen("local-agent-mode-boxmybot", 9),
        ]);
        let shown: Vec<_> = shown
            .iter()
            .map(|a| (a.display_name(), a.last_seen_at))
            .collect();
        assert_eq!(shown, [("Claude", 9), ("other", 1)]);
    }
}
