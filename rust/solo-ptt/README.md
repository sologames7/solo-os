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

## Permissions

1. **Surveillance de l'entrée** — obligatoire (écoute `flagsChanged`). SoloPtt.app, ou Terminal si CLI.
2. **Accessibilité** — seulement si le tap est encore refusé après (1).

Pas besoin de Micro : on règle le volume d'entrée système.

## Limite

Si Cursor a déjà ouvert le micro en exclusif, baisser le volume d'entrée peut ne pas couper sa capture. Dans ce cas, garder le chat vocal ouvert et s'appuyer sur le PTT comme atténuateur.
