//! Error codes returned to clients and services. Codes are stable strings;
//! never reuse a removed code for another meaning.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Unauthenticated,
    Forbidden,
    Banned,
    SessionRevoked,
    AlreadyInMatch,
    AlreadyQueued,
    TicketExpired,
    TicketWrongServer,
    TicketWrongMatch,
    TicketBadSignature,
    IncompatibleVersion,
    ServerFull,
    MatchNotFound,
    NoCapacity,
    Conflict,
    RateLimited,
    Internal,
}
