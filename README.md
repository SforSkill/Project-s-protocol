# Project-s-protocol

Contrats partagés de l'écosystème [Project S](https://github.com/SforSkill/Project-s-docs) : types de match, commandes joueur, replays, contrats du back-end.

| Crate | Rôle |
|---|---|
| `ps-types` | Identifiants de match, `UserCmd`, ticks, angles, version du protocole de jeu |
| `ps-replay` | Conteneur de replay `PSRP` |
| `ps-core-protocol` | Tickets, sanctions, résultats, heartbeats, matchmaking, événements |

```toml
ps-types = { git = "https://github.com/SforSkill/Project-s-protocol", tag = "v0.1.0" }
```

Périmètre : [`SCOPE.md`](SCOPE.md). Contribution : [`CONTRIBUTING.md`](CONTRIBUTING.md). Licence : propriétaire, voir [`LICENSE`](LICENSE).
