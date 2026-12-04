# Changelog

Toutes les versions de `Project-s-protocol`. Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions [SemVer](https://semver.org/lang/fr/).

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
