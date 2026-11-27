//! Match result reported by an official server. The Core records it once:
//! `match_id` is the idempotency key.

use crate::UnixMillis;
use crate::ids::{AccountId, MatchId, ServerId};
use ps_types::Team;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchOutcome {
    Winner(Team),
    Draw,
    /// Ended early (crash, not enough players): never rated.
    Aborted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerResult {
    pub account_id: AccountId,
    pub team: Team,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub damage: u32,
    pub rounds_played: u32,
    /// Left without reconnecting before the end.
    pub abandoned: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchResult {
    pub match_id: MatchId,
    pub server_id: ServerId,
    pub mode: String,
    pub config_version: String,
    pub outcome: MatchOutcome,
    pub rounds_attack: u32,
    pub rounds_defense: u32,
    pub started_at: UnixMillis,
    pub ended_at: UnixMillis,
    pub players: Vec<PlayerResult>,
    /// Object storage key of the replay, when one was recorded.
    pub replay_key: Option<String>,
}
