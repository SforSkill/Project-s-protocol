# Project-s-protocol (contexte agents)

Contrats partagés de Project S. Lire [`SCOPE.md`](SCOPE.md) avant toute modification.

- Ici : types et validations pures. Jamais de simulation, d'E/S, de secret ni de dépendance vers un autre dépôt Project S (`boundaries.toml`).
- Un champ modifié ou retiré casse des consommateurs : version majeure, entrée `BREAKING` au changelog, liste des dépôts touchés dans la PR.
- Les messages de jeu client ↔ serveur ne sont **pas** ici : `ps-sim-net::proto` (Project-s-simulation).
- Noms d'événements et `ErrorCode` : stables, testés dans `crates/ps-core-protocol/tests/contracts.rs`.

Vérification : `cargo fmt --all -- --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked && python ../Project-s-docs/tools/check_boundaries.py`.

Architecture globale : [Project-s-docs](https://github.com/SforSkill/Project-s-docs).
