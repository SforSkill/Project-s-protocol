//! Versioned business events. Consumers must be idempotent: the same
//! `EventEnvelope::id` can be delivered more than once (outbox replay).

use crate::UnixMillis;
use crate::ids::{AccountId, CorrelationId, EventId, MatchId, PartyId, ServerId, SessionId};
use crate::results::MatchResult;
use crate::sanctions::Sanction;
use serde::{Deserialize, Serialize};

pub const ENVELOPE_VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub id: EventId,
    pub envelope_version: u16,
    /// Version of the payload schema of this `kind`.
    pub version: u16,
    pub occurred_at: UnixMillis,
    /// Emitting component, such as `core.trust` or `server/<id>`.
    pub source: String,
    pub correlation_id: CorrelationId,
    pub event: CoreEvent,
}

impl EventEnvelope {
    pub fn kind(&self) -> EventKind {
        self.event.kind()
    }
}

/// How long an event must be kept by the outbox and its consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Persistence {
    /// Kept until every consumer acknowledged it, then purged.
    Transient,
    /// Part of the permanent record (sanctions, results).
    Audit,
}

macro_rules! events {
    ($($kind:ident => $variant:ident { $($field:ident : $ty:ty),* $(,)? } : $persist:ident),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum EventKind { $($variant),* }

        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "type", content = "data", rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum CoreEvent { $($variant { $($field: $ty),* }),* }

        impl CoreEvent {
            pub fn kind(&self) -> EventKind {
                match self { $(CoreEvent::$variant { .. } => EventKind::$variant),* }
            }
        }

        impl EventKind {
            pub const ALL: &'static [EventKind] = &[$(EventKind::$variant),*];

            pub fn persistence(self) -> Persistence {
                match self { $(EventKind::$variant => Persistence::$persist),* }
            }

            pub fn name(self) -> &'static str {
                match self { $(EventKind::$variant => stringify!($kind)),* }
            }
        }
    };
}

events! {
    PLAYER_AUTHENTICATED => PlayerAuthenticated { account_id: AccountId, session_id: SessionId } : Transient,
    PLAYER_SESSION_REVOKED => PlayerSessionRevoked { account_id: AccountId, session_id: SessionId } : Audit,
    PLAYER_BANNED => PlayerBanned { sanction: Sanction } : Audit,
    PLAYER_UNBANNED => PlayerUnbanned { account_id: AccountId, sanction_id: uuid::Uuid } : Audit,
    MATCHMAKING_STARTED => MatchmakingStarted { party_id: PartyId, mode: String } : Transient,
    MATCHMAKING_CANCELLED => MatchmakingCancelled { party_id: PartyId } : Transient,
    MATCH_FOUND => MatchFound { match_id: MatchId, players: Vec<AccountId> } : Transient,
    MATCH_ACCEPTED => MatchAccepted { match_id: MatchId, account_id: AccountId } : Transient,
    MATCH_DECLINED => MatchDeclined { match_id: MatchId, account_id: AccountId } : Transient,
    MATCH_CREATED => MatchCreated { match_id: MatchId, mode: String } : Audit,
    SERVER_ALLOCATED => ServerAllocated { match_id: MatchId, server_id: ServerId, address: String } : Audit,
    SERVER_READY => ServerReady { server_id: ServerId } : Transient,
    MATCH_STARTED => MatchStarted { match_id: MatchId, server_id: ServerId } : Audit,
    PLAYER_DISCONNECTED => PlayerDisconnected { match_id: MatchId, account_id: AccountId } : Transient,
    PLAYER_RECONNECTED => PlayerReconnected { match_id: MatchId, account_id: AccountId } : Transient,
    MATCH_COMPLETED => MatchCompleted { result: MatchResult } : Audit,
    MATCH_ABORTED => MatchAborted { match_id: MatchId, reason: String } : Audit,
    MATCH_RESULT_RECORDED => MatchResultRecorded { match_id: MatchId } : Audit,
    ANTICHEAT_EVIDENCE_CREATED => AnticheatEvidenceCreated { evidence_id: uuid::Uuid, account_id: AccountId, match_id: MatchId, detector: String, detector_version: u32, confidence: f32, object_key: String } : Audit,
    SERVER_UNHEALTHY => ServerUnhealthy { server_id: ServerId, reason: String } : Transient,
    SERVER_DRAINING => ServerDraining { server_id: ServerId } : Transient,
    SERVER_RELEASED => ServerReleased { server_id: ServerId } : Transient,
}
