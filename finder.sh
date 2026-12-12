#!/bin/sh
# Vue colonnes partout. Les tags de la barre gauche sont masqués.
# Les favoris locaux se lisent dans favoris.local (non publié).
set -e
defaults write com.apple.finder FXPreferredViewStyle -string clmv
defaults write com.apple.finder ShowRecentTags -bool false
defaults write com.apple.finder SidebarTagsSectionDisclosedState -bool false
FAV="$HOME/Solo/prive/favoris"
mkdir -p "$FAV"
if [ -f "$HOME/Solo/os/favoris.local" ]; then
  while IFS='|' read -r nom cible; do
    [ -z "$nom" ] && continue
    case "$nom" in \#*) continue ;; esac
    if [ -e "$cible" ]; then
      ln -sfn "$cible" "$FAV/$nom"
    fi
  done < "$HOME/Solo/os/favoris.local"
fi
killall Finder || true
open "$FAV"
