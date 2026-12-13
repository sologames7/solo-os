# solo-secrets

Point d’entrée unique pour les secrets Solo (Rust).

- **Jamais** d’affichage de valeur secrète
- Source de vérité : trousseau macOS, service `solo.secrets`
- Dans les repos : seulement `.env.example`

```bash
cargo run -- rotate-checklist
cargo run -- paths
cargo run -- doctor
cargo run -- example-env
```

Rapport d’audit (privé) : `Solo/prive/admin/audit-secrets.md`
