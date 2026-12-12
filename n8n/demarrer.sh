#!/bin/sh
# Lance n8n pour ce dépôt, sur son port fixe (devport : 3122).
# Les workflows n'écrivent que dans images/ (non publié).
set -e
cd "$(dirname "$0")/.."
command -v n8n >/dev/null 2>&1 || . "$HOME/.nvm/nvm.sh"
mkdir -p images/kardashev
export N8N_PORT=3122
export N8N_RESTRICT_FILE_ACCESS_TO="$PWD/images"
export N8N_DIAGNOSTICS_ENABLED=false
export N8N_VERSION_NOTIFICATIONS_ENABLED=false
export GENERIC_TIMEZONE=Europe/Paris
exec n8n start
