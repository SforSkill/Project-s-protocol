//! Health report of a dedicated server, sent to the orchestrator node agent
//! (and relayed to the Core) outside the simulation loop.

use crate::UnixMillis;
use crate::ids::{AccountId, MatchId, ServerId};
use ps_types::ProtocolVersion;
use ps_types::Team;
use serde::{Deserialize, Serialize};

pub const HEARTBEAT_INTERVAL_MS: UnixMillis = 5_000;
/// A server silent for longer is considered dead and its players unlocked.
pub const HEARTBEAT_TIMEOUT_MS: UnixMillis = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerState {
    Starting,
    Ready,
    Allocated,
    InMatch,
    Draining,
    Stopping,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerHeartbeat {
    pub server_id: ServerId,
    pub match_id: Option<MatchId>,
    pub state: ServerState,
    pub build: String,
    pub game_protocol: ProtocolVersion,
    pub content_version: String,
    pub tick_rate: u32,
    pub players: u32,
    pub max_players: u32,
    /// 99th percentile of the tick duration over the last interval.
    pub tick_p99_us: u32,
    pub sent_at: UnixMillis,
}

impl ServerHeartbeat {
    pub fn is_stale(&self, now: UnixMillis) -> bool {
        now - self.sent_at > HEARTBEAT_TIMEOUT_MS
    }
}

/// One player expected on an allocated match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterEntry {
    pub account_id: AccountId,
    /// Side at the start of the match.
    pub team: Team,
}

/// A match the Core allocated to this server. The server accepts only the
/// listed accounts, each with a ticket for this `match_id`, and reports
/// the result for this `match_id` only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allocation {
    pub match_id: MatchId,
    pub mode: String,
    pub ranked: bool,
    pub map: String,
    pub roster: Vec<RosterEntry>,
    /// The match is aborted by the Core if the server has not reported
    /// `InMatch` by then.
    pub start_before: UnixMillis,
}

/// Answer of the Core to a heartbeat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatReply {
    /// `None` when the server may host official matches; otherwise why not,
    /// in plain words for the operator (outdated protocol, content, build).
    pub incompatible: Option<String>,
    /// The match to host, if any. The same allocation is repeated in every
    /// reply until the match ends (idempotent; a lost reply is harmless).
    pub allocation: Option<Allocation>,
}

/// A player left or came back during an allocated match (server → Core).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Presence {
    Disconnected,
    Reconnected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceReport {
    pub match_id: MatchId,
    pub account_id: AccountId,
    pub event: Presence,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_wire_format() {
        let r = HeartbeatReply {
            incompatible: None,
            allocation: Some(Allocation {
                match_id: MatchId::from_u128(1),
                mode: "competitive".into(),
                ranked: true,
                map: "de_foundry".into(),
                roster: vec![RosterEntry {
                    account_id: AccountId::from_u128(2),
                    team: Team::Attack,
                }],
                start_before: 1_000,
            }),
        };
        let j = serde_json::to_string(&r).unwrap();
        assert_eq!(
            j,
            r#"{"incompatible":null,"allocation":{"match_id":"00000000-0000-0000-0000-000000000001","mode":"competitive","ranked":true,"map":"de_foundry","roster":[{"account_id":"00000000-0000-0000-0000-000000000002","team":"Attack"}],"start_before":1000}}"#
        );
        assert_eq!(serde_json::from_str::<HeartbeatReply>(&j).unwrap(), r);
        let p = PresenceReport {
            match_id: MatchId::from_u128(1),
            account_id: AccountId::from_u128(2),
            event: Presence::Reconnected,
        };
        assert!(
            serde_json::to_string(&p)
                .unwrap()
                .contains(r#""event":"reconnected""#)
        );
    }
}
