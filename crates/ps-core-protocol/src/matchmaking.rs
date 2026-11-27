//! Client ↔ Core matchmaking messages (HTTPS requests, WebSocket notifications).

use crate::UnixMillis;
use crate::ids::{MatchId, PartyId, Region};
use crate::ticket::SignedTicket;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueRequest {
    pub party_id: PartyId,
    pub mode: String,
    pub regions: Vec<Region>,
    /// Measured round-trip time per region, in milliseconds.
    pub ping_ms: Vec<(Region, u32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MatchmakingNotification {
    Searching {
        since: UnixMillis,
    },
    MatchFound {
        match_id: MatchId,
        accept_before: UnixMillis,
    },
    Cancelled {
        reason: crate::ErrorCode,
    },
    /// Everyone accepted and a server is ready.
    Ready {
        address: String,
        ticket: SignedTicket,
    },
}
