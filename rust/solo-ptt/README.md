# solo-ptt

Deux modes :

- **Public** (défaut, plus sûr) : micro coupé, **Control gauche** maintenu (≥ 150 ms) pour parler.
- **Privé** : micro toujours ouvert.

Basculer : menu barre de menus, ou **⌘⇧M** (ne prend pas Control). Dernier mode : `~/Solo/os/runtime/solo-ptt.mode`.

Sur MacBook Pro M2, la touche tout en bas à gauche est **fn/globe**. Control est **juste à droite**.

## Lancer

```bash
solo-ptt
solo-launch ptt
open -a SoloPtt
```

Option fn : `solo-ptt --fn` ou `key = "fn"` dans `~/Solo/os/solo-ptt.toml`.

## Musique (PTT)

En mode Public, à l'appui Control gauche (≥ 150 ms) : pause Spotify et/ou Musique **s'ils jouaient**.
Au relâchement : reprise **uniquement** de ceux qui jouaient avant. Déjà en pause → intact.
AppleScript sans `activate` (pas de focus). Désactiver : `pause_music = false` dans `~/Solo/os/solo-ptt.toml`.

Opera / navigateur : non couverts (pas d'API propre sans focus ni toucher aux onglets).

## Permissions

1. **Surveillance de l'entrée** — obligatoire (écoute `flagsChanged`). SoloPtt.app, ou Terminal si CLI.
2. **Accessibilité** — seulement si le tap est encore refusé après (1).
3. **Automatisation** — SoloPtt → **Spotify** (et **Musique** si utilisée), pour la coupure PTT. Une fois, dans Réglages Système > Confidentialité et sécurité > Automatisation. Sans ça, le PTT micro marche mais Spotify ne coupe pas (erreur −1743 / −1744).

### Signature et TCC

`SoloPtt.app` est souvent **non signée**. Après chaque copie du binaire :

```bash
codesign --force --deep -s - ~/Applications/SoloPtt.app
```

Puis relancer SoloPtt. Si la coupure Spotify disparaît après un rebuild : re-cocher Automatisation (macOS oublie parfois l’entrée TCC quand le binaire change).

Pas besoin de Micro : on règle le volume d'entrée système.

## Limite

Si Cursor a déjà ouvert le micro en exclusif, baisser le volume d'entrée peut ne pas couper sa capture. Dans ce cas, garder le chat vocal ouvert et s'appuyer sur le PTT comme atténuateur.
