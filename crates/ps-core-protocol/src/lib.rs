//! Contracts of the Project S back-end: what the Core, the dedicated servers,
//! the orchestrator and the anti-cheat exchange. Data only: no transport, no
//! storage, no secret. Each contract carries its own version; see
//! `docs/contracts.md` for the compatibility rules.

pub mod error;
pub mod events;
pub mod heartbeat;
pub mod ids;
pub mod matchmaking;
pub mod results;
pub mod sanctions;
pub mod ticket;

pub use error::ErrorCode;
pub use events::{CoreEvent, EventEnvelope, EventKind};
pub use ids::{AccountId, CorrelationId, EventId, MatchId, PartyId, Region, ServerId, SessionId};

/// Unix time in milliseconds (UTC), the only timestamp format of the contracts.
pub type UnixMillis = i64;
