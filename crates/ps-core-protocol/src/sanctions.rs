//! Sanctions decided by the Trust domain of the Core. Servers only enforce them.

use crate::UnixMillis;
use crate::ids::AccountId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SanctionKind {
    Ban,
    Suspension,
    MatchmakingCooldown,
    ChatRestriction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SanctionScope {
    /// Every official service.
    Global,
    /// Competitive queues only.
    Ranked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sanction {
    pub id: uuid::Uuid,
    pub account_id: AccountId,
    pub kind: SanctionKind,
    pub scope: SanctionScope,
    /// Stable reason code, never free text from a moderator.
    pub reason_code: String,
    pub starts_at: UnixMillis,
    /// `None` = permanent.
    pub ends_at: Option<UnixMillis>,
}

impl Sanction {
    pub fn is_active(&self, now: UnixMillis) -> bool {
        now >= self.starts_at && self.ends_at.is_none_or(|end| now < end)
    }

    /// Whether this sanction forbids joining an official match.
    pub fn blocks_official_play(&self, now: UnixMillis, ranked: bool) -> bool {
        self.is_active(now)
            && match self.kind {
                SanctionKind::Ban | SanctionKind::Suspension => {
                    self.scope == SanctionScope::Global || ranked
                }
                SanctionKind::MatchmakingCooldown => ranked,
                SanctionKind::ChatRestriction => false,
            }
    }
}
