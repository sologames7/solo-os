# Solo

Interface locale. Le dépôt public ne contient que l'architecture, les configurations et le code.

## Boussole

Accumuler du bitcoin. L'interface affiche un équivalent bitcoin à partir du cours public. Elle ne lit aucun compte bancaire.

## Langage

Tout ce qu'on code pour Solo : **Rust**. Pas d'exception sans décision explicite.

## Couches

1. Souleman
2. Cursor, l'interface
3. ChatGPT, Claude, Gemini
4. L'arborescence, second cerveau
5. Le Finder, machine privée
6. L'open source

## Fichiers

- `index.html` ouvre le schéma tout seul, montre le cours, convertit un montant, et tient la checklist du jour.
- `finder.sh` passe le Finder en colonnes et replie les tags.
- `tri.py` prépare des albums. Jev (TypeSafe) est le modèle probabiliste visé. Sans clé, le tri reste local et n'envoie aucune image.
- `couches.jpg` est le schéma des six couches.
- `n8n/demarrer.sh` lance n8n en local sur le port 3122. Les workflows n'écrivent que dans `images/`, qui n'est pas publié.
- `n8n/kardashev-images.json` est le workflow des dix images de l'échelle de Kardashev. La clé OpenAI se pose dans n8n, jamais dans le dépôt.

## Second cerveau — privé / public

Boussole : maximiser les euros pour stacker du bitcoin. Société d'artistes = créer de la confiance, puis vendre l'art.

- **Privé** (machine seulement) : santé, corps, maison, admin, factures, photos, relations, notes brutes.
- **Public** (business et relationnel) : `art/`, `confiance/`, `business/`, `outils/`.
- **MTF** (`thegoldmine`) : pilotage de l'activité.
- **solo-os** (ce dépôt) : architecture, configs, code. Jamais de données privées.

Script local `tri-cerveau.sh` : classe un fichier vers privé ou public, avec un nom court.

## Confidentialité

Photos, documents sensibles, chemins personnels et identifiants restent sur la machine. Ils ne sont pas dans ce dépôt.

## Raycast → Rust

Carte Free + Pro : `outils/raycast-carte.md`.

Crate `rust/solo-launch` (v0) :

```bash
cd rust/solo-launch
cargo run -- list
cargo run -- open Cursor
cargo run -- search carte
cargo run -- clip
cargo run -- clips
cargo run -- doctor
```

Clipboard illimité local = avantage Pro, sans cloud. IA = Cursor. Pas de keylogger.

