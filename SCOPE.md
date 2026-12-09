# Périmètre de Project-s-protocol

## 1. Mission
Définir les contrats partagés par tous les composants de Project S : types de match, commandes joueur, conteneur de replay, contrats du back-end (tickets, sanctions, résultats, heartbeats, événements). Rien d'autre.

## 2. Responsabilités
| Crate | Contenu |
|---|---|
| `ps-types` | `PlayerId` (slot de match), `EntityId`, `Team`, `UserCmd`/`Buttons`/`ButtonEvent`, `TickRate`/`SimTime`, `ViewAngles`, `ProtocolVersion` du protocole de jeu |
| `ps-replay` | Conteneur de replay `PSRP` (magic, version, trames auto-vérifiées) ; l'encodage des trames appartient à l'appelant |
| `ps-core-protocol` | Identifiants globaux (`AccountId`, `MatchId`, `ServerId`, `SessionId`, `PartyId`, `EventId`, `CorrelationId`), `ErrorCode`, ticket de connexion (`TicketClaims`, `SignedTicket`), sanctions, résultats de match, heartbeat serveur et réponse du Core (`HeartbeatReply`, `Allocation`), présence des joueurs, matchmaking, enveloppe et catalogue d'événements |

## 3. Ne contient jamais
Simulation, rendu, accès réseau ou base de données, logique métier (au-delà de validations pures et locales comme `TicketClaims::validate`), clé ou secret, valeur de gameplay.

## 4. Dépendances autorisées
`serde`, `glam`, `uuid`, `serde_json`, `thiserror`. Entre crates : `ps-core-protocol → ps-types`.

## 5. Dépendances interdites
Tout autre dépôt Project S, Bevy/wgpu, runtimes async, clients HTTP/SQL. Vérifié par `boundaries.toml` en CI.

## 6. Interfaces publiques
Les types réexportés à la racine de chaque crate. Les modules internes ne sont pas un contrat.

## 7. Contrats
- Messages de jeu : leur schéma est dans `ps-sim-net::proto` (Project-s-simulation), car il sérialise l'état de simulation ; leur version est `ps_types::PROTOCOL_VERSION`.
- Transport : `ps_transport::TRANSPORT_VERSION` (Project-s-netcode).
- Back-end : `ps-core-protocol`, encodé en JSON ; noms d'événements et codes d'erreur stables (testés).
- Replays : [`docs/replay-format.md`](docs/replay-format.md).

## 8. Performance
`ps-types` est sur le chemin critique (une `UserCmd` par tick et par joueur) : types `Copy`, aucune allocation dans `UserCmd` hors du vecteur borné d'événements.

## 9. Sécurité
Le ticket est signé par le Core (Ed25519) sur `TicketClaims::signing_payload()` ; seuls les serveurs détiennent les clés publiques. Aucun type ne transporte de secret.

## 10. Compilation
`cargo build --workspace`

## 11. Tests
`cargo test --workspace` : conversions d'angles, commandes, versions, round-trip JSON des contrats, noms d'événements, validité des tickets et sanctions.

## 12. Versionnement
SemVer. Tout changement incompatible d'un contrat = version majeure du crate concerné et entrée `BREAKING` dans `CHANGELOG.md`. Champs ajoutés : optionnels (`Option`, `#[serde(default)]`).

## 13. Déploiement
Bibliothèque : tag Git `vX.Y.Z` consommé par référence Git épinglée (`tag` + `Cargo.lock`). Aucune publication sur crates.io.

## 14. Limites connues
- La vérification de signature des tickets n'est pas encore implémentée côté serveur (mode officiel prévu).
- Les contrats back-end ne sont consommés par aucun service : le Core, l'orchestrateur et l'anti-cheat sont au stade du périmètre.
