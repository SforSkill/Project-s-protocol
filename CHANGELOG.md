# Changelog

Toutes les versions de `Project-s-protocol`. Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions [SemVer](https://semver.org/lang/fr/).

## [0.1.0] - 2026-11-27

Première version, extraite de `SforSkill/Projet-S` (historique conservé).

### Ajouté
- `ps-types` : identifiants de match, `UserCmd`, ticks, `ViewAngles` (issus de `engine-core`), `ProtocolVersion` et `PROTOCOL_VERSION` du protocole de jeu.
- `ps-replay` : conteneur `PSRP` (ex-`engine-replay`, format inchangé).
- `ps-core-protocol` : identifiants globaux, codes d'erreur, tickets de connexion, sanctions, résultats, heartbeats, matchmaking, enveloppe et catalogue des 22 événements métier.
