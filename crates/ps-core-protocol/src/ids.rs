//! Global identifiers. In-match slots (`ps_types::PlayerId`) are distinct:
//! an account gets a slot only for the lifetime of a match.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! uuid_id {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            pub const fn from_u128(v: u128) -> Self {
                Self(Uuid::from_u128(v))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    )*};
}

uuid_id!(
    /// Player account, unique across the ecosystem.
    AccountId,
    /// One official or community match.
    MatchId,
    /// One running dedicated server instance.
    ServerId,
    /// Authenticated client session (revocable).
    SessionId,
    /// Group of players queuing together.
    PartyId,
    /// Unique event identifier, used for deduplication.
    EventId,
    /// Ties together the events of one business flow.
    CorrelationId,
);

/// Region code such as `eu-west`. Ordered so it can key a `BTreeMap`
/// (deterministic iteration in the Core).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Region(pub String);
