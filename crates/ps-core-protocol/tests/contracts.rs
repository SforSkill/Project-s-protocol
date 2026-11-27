use ps_core_protocol::events::{ENVELOPE_VERSION, Persistence};
use ps_core_protocol::heartbeat::{ServerHeartbeat, ServerState};
use ps_core_protocol::ids::{CorrelationId, EventId};
use ps_core_protocol::results::{MatchOutcome, MatchResult, PlayerResult};
use ps_core_protocol::sanctions::{Sanction, SanctionKind, SanctionScope};
use ps_core_protocol::ticket::{TICKET_VERSION, TicketClaims};
use ps_core_protocol::*;
use ps_types::{PROTOCOL_VERSION, Team};

fn claims() -> TicketClaims {
    TicketClaims {
        version: TICKET_VERSION,
        ticket_id: uuid::Uuid::from_u128(1),
        account_id: AccountId::from_u128(2),
        session_id: SessionId::from_u128(3),
        match_id: MatchId::from_u128(4),
        server_id: ServerId::from_u128(5),
        team: Team::Attack,
        ranked: true,
        game_protocol: PROTOCOL_VERSION,
        issued_at: 1_000_000,
        expires_at: 1_060_000,
    }
}

#[test]
fn ticket_opens_only_its_server_and_match() {
    let c = claims();
    assert_eq!(
        c.validate_for_match(c.server_id, c.match_id, 1_010_000),
        Ok(())
    );
    assert_eq!(
        c.validate(ServerId::from_u128(9), 1_010_000),
        Err(ErrorCode::TicketWrongServer)
    );
    assert_eq!(
        c.validate_for_match(c.server_id, MatchId::from_u128(9), 1_010_000),
        Err(ErrorCode::TicketWrongMatch)
    );
}

#[test]
fn ticket_expires() {
    let c = claims();
    assert_eq!(
        c.validate(c.server_id, 1_070_000),
        Err(ErrorCode::TicketExpired)
    );
    assert_eq!(
        c.validate(c.server_id, 900_000),
        Err(ErrorCode::TicketExpired)
    );
}

#[test]
fn signing_payload_is_stable_and_bound_to_claims() {
    let a = claims();
    let mut b = claims();
    assert_eq!(a.signing_payload(), b.signing_payload());
    b.match_id = MatchId::from_u128(42);
    assert_ne!(a.signing_payload(), b.signing_payload());
    assert!(a.signing_payload().starts_with(ticket::SIGNING_CONTEXT));
}

fn ban(ends_at: Option<i64>, kind: SanctionKind, scope: SanctionScope) -> Sanction {
    Sanction {
        id: uuid::Uuid::from_u128(7),
        account_id: AccountId::from_u128(2),
        kind,
        scope,
        reason_code: "cheating.aimbot".into(),
        starts_at: 100,
        ends_at,
    }
}

#[test]
fn sanctions_block_official_play() {
    let perma = ban(None, SanctionKind::Ban, SanctionScope::Global);
    assert!(perma.blocks_official_play(1_000_000, false));
    let ended = ban(Some(200), SanctionKind::Ban, SanctionScope::Global);
    assert!(!ended.blocks_official_play(300, true));
    let cooldown = ban(
        Some(1_000),
        SanctionKind::MatchmakingCooldown,
        SanctionScope::Ranked,
    );
    assert!(cooldown.blocks_official_play(500, true));
    assert!(!cooldown.blocks_official_play(500, false));
}

#[test]
fn event_names_are_the_wire_names() {
    for kind in EventKind::ALL {
        let json = serde_json::to_string(kind).unwrap();
        assert_eq!(json, format!("\"{}\"", kind.name()));
    }
    assert_eq!(EventKind::ALL.len(), 22);
    assert_eq!(EventKind::PlayerBanned.persistence(), Persistence::Audit);
}

#[test]
fn envelope_round_trips() {
    let result = MatchResult {
        match_id: MatchId::from_u128(4),
        server_id: ServerId::from_u128(5),
        mode: "competitive".into(),
        config_version: "1".into(),
        outcome: MatchOutcome::Winner(Team::Defense),
        rounds_attack: 12,
        rounds_defense: 16,
        started_at: 1,
        ended_at: 2,
        players: vec![PlayerResult {
            account_id: AccountId::from_u128(2),
            team: Team::Defense,
            kills: 20,
            deaths: 10,
            assists: 3,
            damage: 2500,
            rounds_played: 28,
            abandoned: false,
        }],
        replay_key: Some("replays/4.psrp".into()),
    };
    let env = EventEnvelope {
        id: EventId::from_u128(10),
        envelope_version: ENVELOPE_VERSION,
        version: 1,
        occurred_at: 3,
        source: "server/5".into(),
        correlation_id: CorrelationId::from_u128(11),
        event: CoreEvent::MatchCompleted { result },
    };
    let json = serde_json::to_string(&env).unwrap();
    assert!(json.contains("\"type\":\"MATCH_COMPLETED\""));
    let back: EventEnvelope = serde_json::from_str(&json).unwrap();
    assert_eq!(back, env);
    assert_eq!(back.kind(), EventKind::MatchCompleted);
}

#[test]
fn heartbeat_staleness() {
    let hb = ServerHeartbeat {
        server_id: ServerId::from_u128(5),
        match_id: None,
        state: ServerState::Ready,
        build: "0.2.0".into(),
        game_protocol: PROTOCOL_VERSION,
        content_version: "0.1.0".into(),
        tick_rate: 128,
        players: 0,
        max_players: 10,
        tick_p99_us: 900,
        sent_at: 0,
    };
    assert!(!hb.is_stale(heartbeat::HEARTBEAT_TIMEOUT_MS));
    assert!(hb.is_stale(heartbeat::HEARTBEAT_TIMEOUT_MS + 1));
}
