# Format des replays (`.psrp`)

Un serveur lancé avec `--replays DOSSIER` enregistre un fichier par match. Le
serveur embarqué du client enregistre dans `<dossier de config>/replays`.

## Conteneur (`ps-replay`), version 2

Écrite depuis ps-replay 0.2.0. Tous les entiers sont en little-endian.

```text
"PSRP" | u32 version=2 | u32 header_len | header
bloc*   : u8 1 | u32 premier_tick | u32 dernier_tick | u32 trames
          | u32 taille_brute | u32 taille_stockée | u8 codec | u32 fnv1a(stocké) | stocké
          stocké = codec(brut), brut = { u32 tick | u32 len | payload }*
index   : u8 2 | u32 n | { u32 premier_tick | u32 dernier_tick | u32 trames | u64 offset }*
trailer : u8 3 | [u8;32] sha256(octets avant le trailer) | u16 sig_len | sig
          | u16 sig_len | u64 offset_index | "PSRE"
```

| Exigence | Comment |
|---|---|
| Compression | chaque bloc est compressé en DEFLATE (`codec` 1), ou stocké tel quel (`codec` 0) quand la compression ne gagne rien |
| Index temporel | l'index associe des plages de ticks à des offsets : `ReplayFile::frames_in(a, b)` ne décode que les blocs concernés |
| Intégrité | une somme FNV-1a par bloc ; le trailer contient le SHA-256 de tout le fichier qui le précède |
| Signature | le trailer peut porter une signature de ce SHA-256 (jusqu'à 1 Ko). ps-replay ne signe pas et ne vérifie pas : c'est l'appelant (le serveur, avec sa clé Ed25519) |
| Reprise après interruption | un bloc est fermé au plus tard tous les 128 ticks (1 s à 128 Hz) ou 256 Kio. Un fichier coupé par un plantage n'a ni index ni trailer : il se lit jusqu'à son dernier bloc complet (`Status::Unfinished`, ou `Corrupt` si le dernier bloc est coupé) |
| Chargement progressif | le lecteur en flux (`ReplayReader`) décode bloc par bloc ; `ReplayFile` donne l'accès direct, bloc par bloc, à un fichier en mémoire |
| Compatibilité historique | les fichiers version 1 (ci-dessous) restent lus par les deux lecteurs (`Status::Legacy`) |

Un fichier n'est déclaré `Complete` que si l'index et le trailer sont présents
**et** que le SHA-256 recalculé correspond. Sinon, il est relu en parcourant les
blocs, et son statut dit pourquoi.

### Ancienne version 1

```text
"PSRP" | u32 version=1 | u32 header_len | header
       | { u32 len | u32 fnv1a(payload) | payload }*
```

Pas de tick dans le conteneur (il est dans la charge utile), pas de
compression, pas d'empreinte globale.

## Contenu (`ps_sim_net::record`, Project-s-simulation)

Un replay enregistre les **entrées** de la simulation, pas son état :
- l'en-tête (`ReplayHeader`) contient la version du jeu, la carte, le profil et
  les règles, la configuration de simulation, la graine, l'empreinte des données
  (`GameData::fingerprint`) et l'heure de début ;
- chaque trame contient les entrées d'un tick : commandes des joueurs,
  arrivées et départs, commandes d'administration.

La simulation est déterministe pour une graine et un flux d'entrées donnés,
bots compris. Rejouer les entrées sur une `Sim` neuve, avec les mêmes données,
reproduit donc le match à l'identique : les états, les images clés et les
checkpoints se reconstruisent à partir des entrées, au hash d'état près
(`docs/replay-branching.md` de Project-s-simulation).

## Limites

- Si les données du jeu (`configs/`, `maps/`) changent, les anciens replays ne
  sont plus rejouables. L'empreinte de l'en-tête permet de le détecter.
- L'en-tête contient la graine du match, qui fixe la dispersion des tirs : un
  replay ne doit être diffusé qu'une fois le match terminé.
