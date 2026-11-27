//! Connection ticket: issued by the Core, checked by an official server
//! before it accepts a player. The Core signs `signing_payload()` with its
//! private key (Ed25519); servers only hold the public keys, listed by `key_id`.

use crate::ids::{AccountId, MatchId, ServerId, SessionId};
use crate::{ErrorCode, UnixMillis};
use ps_types::{ProtocolVersion, Team};
use serde::{Deserialize, Serialize};

pub const TICKET_VERSION: u16 = 1;
/// Domain separation prefix of the signed bytes.
pub const SIGNING_CONTEXT: &[u8] = b"PS-TICKET-V1\0";
/// Clock skew tolerated between the Core and a server.
pub const MAX_CLOCK_SKEW_MS: UnixMillis = 5_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketClaims {
    pub version: u16,
    pub ticket_id: uuid::Uuid,
    pub account_id: AccountId,
    pub session_id: SessionId,
    pub match_id: MatchId,
    pub server_id: ServerId,
    pub team: Team,
    pub ranked: bool,
    pub game_protocol: ProtocolVersion,
    pub issued_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedTicket {
    pub claims: TicketClaims,
    /// Identifies the Core public key, so keys can rotate.
    pub key_id: String,
    /// Ed25519 signature (64 bytes) of `claims.signing_payload()`.
    pub signature: Vec<u8>,
}

impl TicketClaims {
    /// Bytes covered by the signature: context, then the JSON of the claims.
    /// The field order of the struct is part of the contract.
    pub fn signing_payload(&self) -> Vec<u8> {
        let mut out = SIGNING_CONTEXT.to_vec();
        out.extend(serde_json::to_vec(self).expect("claims are plain data"));
        out
    }

    /// Checks everything but the signature: version, target and validity window.
    pub fn validate(&self, server: ServerId, now: UnixMillis) -> Result<(), ErrorCode> {
        if self.version != TICKET_VERSION {
            return Err(ErrorCode::IncompatibleVersion);
        }
        if self.server_id != server {
            return Err(ErrorCode::TicketWrongServer);
        }
        if now + MAX_CLOCK_SKEW_MS < self.issued_at || now > self.expires_at + MAX_CLOCK_SKEW_MS {
            return Err(ErrorCode::TicketExpired);
        }
        if self.expires_at <= self.issued_at {
            return Err(ErrorCode::TicketExpired);
        }
        Ok(())
    }

    /// The ticket only opens the match it was issued for.
    pub fn validate_for_match(
        &self,
        server: ServerId,
        matched: MatchId,
        now: UnixMillis,
    ) -> Result<(), ErrorCode> {
        self.validate(server, now)?;
        if self.match_id != matched {
            return Err(ErrorCode::TicketWrongMatch);
        }
        Ok(())
    }
}
