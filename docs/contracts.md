# Contrats du back-end (`ps-core-protocol`)

Encodage : JSON (UTF-8). Horodatages : `UnixMillis` (ms depuis l'epoch, UTC). Identifiants : UUID textuels.

## Compatibilité

- Ajouter un champ : optionnel (`Option<T>` ou `#[serde(default)]`), version mineure.
- Retirer, renommer ou changer le type d'un champ, d'un nom d'événement ou d'un `ErrorCode` : version majeure et entrée `BREAKING` au changelog. Un nom retiré n'est jamais réutilisé.
- Chaque contrat porte sa version : `TICKET_VERSION`, `ENVELOPE_VERSION`, `EventEnvelope::version` (schéma du contenu de l'événement).

## Ticket de connexion

1. Le Core produit `TicketClaims` pour un compte, un match et un serveur précis, valable quelques dizaines de secondes.
2. Il signe `signing_payload()` (`PS-TICKET-V1\0` + JSON des claims, dans l'ordre des champs) avec sa clé privée Ed25519 identifiée par `key_id`.
3. Le serveur officiel vérifie la signature avec la clé publique `key_id`, puis `validate_for_match(server_id, match_id, now)`.

Un ticket n'ouvre donc qu'un seul match sur un seul serveur. La clé privée ne quitte jamais le Core.

## Événements

`EventEnvelope { id, envelope_version, version, occurred_at, source, correlation_id, event }`, avec `event` sérialisé `{"type": "MATCH_COMPLETED", "data": {...}}`. Les consommateurs dédupliquent sur `id` : un événement peut être livré plusieurs fois. `EventKind::persistence()` indique si l'événement relève de l'audit permanent ou d'une rétention courte.

## Résultats

`MatchResult.match_id` est la clé d'idempotence : le Core enregistre un résultat une seule fois, même si le serveur le renvoie.

## Heartbeat

Toutes les `HEARTBEAT_INTERVAL_MS` ; un serveur muet plus de `HEARTBEAT_TIMEOUT_MS` est considéré mort, et ses joueurs sont déverrouillés.
