//! Health report of a dedicated server, sent to the orchestrator node agent
//! (and relayed to the Core) outside the simulation loop.

use crate::UnixMillis;
use crate::ids::{MatchId, ServerId};
use ps_types::ProtocolVersion;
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
