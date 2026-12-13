#!/bin/sh
# Classe un fichier vers prive/ ou public/ selon le premier argument.
# Usage :
#   tri-cerveau.sh prive chemin [sous-dossier]
#   tri-cerveau.sh public chemin [sous-dossier]
# Ne publie rien. Ne lit aucune clé.
set -e
cote="$1"
src="$2"
sous="${3:-savoir}"
root="$HOME/Solo"
case "$cote" in
  prive|public) ;;
  *) echo "usage: $0 prive|public FICHIER [sous-dossier]"; exit 2 ;;
esac
[ -f "$src" ] || { echo "fichier introuvable: $src"; exit 1; }
dest="$root/$cote/$sous"
mkdir -p "$dest"
base=$(basename "$src")
# nom court : 16 caractères max + extension
ext="${base##*.}"
stem="${base%.*}"
stem=$(printf '%s' "$stem" | tr '[:upper:]' '[:lower:]' | tr -cd 'a-z0-9-' | cut -c1-16)
[ -n "$stem" ] || stem="piece"
out="$dest/$stem.$ext"
i=1
while [ -e "$out" ]; do
  out="$dest/${stem}-$i.$ext"
  i=$((i+1))
done
mv "$src" "$out"
printf '%s -> %s\n' "$base" "$out"
