# Carte Raycast → Solo (Rust)

Objectif : garder les avantages, coder en Rust, brancher sur le second cerveau.
Pas un clone en une nuit. Découpage en couches.
IA = déjà Cursor. Store d'extensions = skills Rust, pas un clone.

## Gratuit — ce que Raycast fait

| Fonction | Ce que ça fait | Priorité Solo | Statut Solo |
|---|---|---|---|
| Launcher apps | Ouvre apps, fichiers, commandes | Haute | `solo-launch list` / `open` |
| Recherche fichiers | Spotlight-like dans le home / racines | Haute | `solo-launch search` |
| Clipboard History | Historique copier-coller (retenue limitée free) | Haute | `clip` + `clips` → prive |
| Quicklinks | Raccourcis URL / chemins | Moyenne | Plus tard |
| Calculator | Calcul dans la palette | Basse | Plus tard |
| Snippets | Expansion de texte | Moyenne | Plus tard |
| Capture annotée | Zone / écran + dessin → presse-papiers | Haute | `solo-snip` **v0** |
| Emoji Picker | Insertion emoji | Basse | Plus tard |
| Window Management | Snap / resize fenêtres | Moyenne | Phase `solo-win` |
| Floating Notes | Notes flottantes | Moyenne | Notes → `Solo/prive/savoir` |
| System commands | Quit, lock, sleep, empty trash… | Moyenne | Plus tard |
| Kill process | Tuer un process | Moyenne | Plus tard |
| Color picker | Pipette couleur | Basse | Plus tard |
| Contacts / Calendar | Données Apple | Basse | Hors scope court |
| Script Commands | Scripts perso dans la palette | Haute | CLI Solo + skills |
| Extensions store (3000+) | Communauté | Basse | **Pas cloné** — skills Rust |
| Custom extensions | Dev d'extensions | Moyenne | Skills + crates Solo |
| Hotkey global | Palette au raccourci | Haute | Plus tard (capture hotkey, pas keylogger) |
| Widgets menu bar | Mini widgets | Basse | Plus tard |
| iOS companion | App iPhone | Basse | Hors scope Mac |

## Pro / Premium — avantages à garder

| Fonction Pro | Avantage | Approche Solo |
|---|---|---|
| Clipboard illimité | Historique sans plafond free | Historique local illimité dans `prive/savoir/clips` |
| Cloud Sync | Sync multi-Mac | Plus tard : NAS / sync chiffré — jamais keylogger |
| Dictation illimitée | Parole → texte | Voice Chat Cursor + dictée macOS (pas Raycast) |
| Translator | Traduction rapide | Plus tard |
| Custom themes | Look perso | Plus tard |
| Custom window commands | Layouts avancés | `solo-win` |
| AI Chat / Commands | Chat + actions IA | **Déjà Cursor / Grok** — pas à recoder |
| AI Screen / Vision | Capture + question | Cursor |
| AI Memory / MCP / BYOK | Contexte + outils | Cursor skills + MCP |
| Advanced clipboard (images, etc.) | Plus que du texte | Phase 2 clips (images) |
| Focus / scheduled AI | Automation | Plus tard si besoin |

## Hors scope volontaire

- Store d'extensions communautaire
- Recoder l'IA Raycast (déjà Cursor)
- Listener clavier global permanent (refusé — keylogger)
- iOS companion

## Plan de code (Rust)

| # | Crate / cmd | Couche | État |
|---|---|---|---|
| 1 | `solo-launch` | apps, search, clip, doctor | **v0 vivant** |
| 2 | historique clips riche | texte + images → prive | Suite |
| 3 | `solo-ptt` | Control gauche maintenu, 150 ms | **v0 vivant** |
| 3b | `solo-snip` | capture annotée (bouton flottant) | v0 local |
| 4 | `solo-win` | fenêtres | Ensuite |
| 5 | hotkey palette | UI légère | Ensuite |
| 6 | sync NAS chiffré | Pro sync | Après reset machine |

Règle : tout en Rust. Privé hors dépôt public.
