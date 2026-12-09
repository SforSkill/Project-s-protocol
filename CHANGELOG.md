# Changelog

Toutes les versions de `Project-s-protocol`. Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions [SemVer](https://semver.org/lang/fr/).

## [0.2.0](https://github.com/SforSkill/Project-s-protocol/compare/v0.1.1...v0.2.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **replay:** `ReplayWriter::frame` prend le tick (`frame(tick, payload)`) et un enregistrement se termine par `finish(signature)`. Consommateur touché : Project-s-simulation (`ps_sim_net::record`).

### Features

* **core-protocol:** allocation dans la réponse au heartbeat, présence des joueurs, Region ordonnée ([#5](https://github.com/SforSkill/Project-s-protocol/issues/5)) ([e4819e9](https://github.com/SforSkill/Project-s-protocol/commit/e4819e93c5aeb8ded00d1241c28470b347423e62))
* **replay:** conteneur PSRP v2 — blocs compressés, index temporel, SHA-256, signature ([89a6991](https://github.com/SforSkill/Project-s-protocol/commit/89a699127d4575d47f189985bf2daf682c260543))


### Bug Fixes

* **deps:** serde 1.0.230 (1.0.229 yanked); release-please bumps the ps-types requirement ([#8](https://github.com/SforSkill/Project-s-protocol/issues/8)) ([88273e3](https://github.com/SforSkill/Project-s-protocol/commit/88273e34d861b5d789e5c792dc8b0c059348442b))
* **deps:** serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659) ([9b32f26](https://github.com/SforSkill/Project-s-protocol/commit/9b32f26ad16070777c7bd13b5a5f1c5ab6911011))

## [0.1.1](https://github.com/SforSkill/Project-s-protocol/compare/v0.1.0...v0.1.1) (2026-12-04)


### Bug Fixes

* **types:** ajoute le module detmath oublié ([7c7a873](https://github.com/SforSkill/Project-s-protocol/commit/7c7a873372f7e9e48f81d3eadbbd180ad6bc1cfb))
* **types:** fonctions trigonométriques indépendantes de la plateforme (DetMath) ([05061d8](https://github.com/SforSkill/Project-s-protocol/commit/05061d8dc408ba4cef2ef758bd186915d986f517))
* **types:** fonctions trigonométriques indépendantes de la plateforme (DetMath) ([39ea634](https://github.com/SforSkill/Project-s-protocol/commit/39ea63459dfb7dbe86fdb4661787ce0ad9cc6cff))

## [0.1.0] - 2026-11-27

Première version, extraite de `SforSkill/Projet-S` (historique conservé).

### Ajouté
- `ps-types` : identifiants de match, `UserCmd`, ticks, `ViewAngles` (issus de `engine-core`), `ProtocolVersion` et `PROTOCOL_VERSION` du protocole de jeu.
- `ps-replay` : conteneur `PSRP` (ex-`engine-replay`, format inchangé).
- `ps-core-protocol` : identifiants globaux, codes d'erreur, tickets de connexion, sanctions, résultats, heartbeats, matchmaking, enveloppe et catalogue des 22 événements métier.
