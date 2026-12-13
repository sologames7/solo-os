# solo-launch

Remplacement Raycast **par couches**, en Rust.

## v0

```bash
cargo run -- list
cargo run -- open Cursor
cargo run -- search tiktok
cargo run -- clip
cargo run -- clips
cargo run -- doctor
cargo run -- ptt
```

Binaire après `cargo build --release` : `rust/solo-launch/target/release/solo-launch`, copié vers `~/Solo/os/bin/` (hors git). `doctor` affiche le chemin trouvé.

| Cmd | Avantage Raycast gardé |
|---|---|
| `list` / `open` | Launcher apps |
| `search` | Recherche fichiers (sous `~/Solo`) |
| `clip` / `clips` | Clipboard → historique **illimité local** (avantage Pro) |
| `doctor` | Santé du second cerveau |

Pas de keylogger. Pas de hotkey global en v0.
L'IA reste Cursor. Le store d'extensions n'est pas cloné.

Carte Free + Pro : `../../../public/outils/raycast-carte.md` (depuis `Solo/os/rust`).
