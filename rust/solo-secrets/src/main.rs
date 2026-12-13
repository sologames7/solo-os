//! solo-secrets — point d'entrée secrets Solo (Rust).
//! Ne lit / n'affiche jamais la valeur d'un secret.
//!
//!   solo-secrets doctor           vérifie la présence Keychain (noms)
//!   solo-secrets rotate-checklist ordre de rotation P0→P2
//!   solo-secrets paths            chemins à risque (logs, history)
//!   solo-secrets example-env      imprime un .env.example (sans valeurs)

use std::env;
use std::process::{Command, exit};

const KEYCHAIN_SERVICE: &str = "solo.secrets";

/// Noms logiques à stocker dans le trousseau (compte = nom de clé).
const REQUIRED_KEYS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "GITHUB_TOKEN",
    "STRIPE_SECRET_KEY",
];

fn keychain_has(account: &str) -> bool {
    Command::new("security")
        .args([
            "find-generic-password",
            "-s",
            KEYCHAIN_SERVICE,
            "-a",
            account,
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn doctor() {
    println!("service Keychain: {KEYCHAIN_SERVICE}");
    println!("(aucune valeur affichée)\n");
    let mut missing = 0;
    for k in REQUIRED_KEYS {
        let ok = keychain_has(k);
        println!("{} {}", if ok { "OK " } else { "MANQUE" }, k);
        if !ok {
            missing += 1;
        }
    }
    if missing > 0 {
        println!(
            "\n{missing} clé(s) absente(s). Ajout manuel:\n  security add-generic-password -s {KEYCHAIN_SERVICE} -a NOM -w"
        );
        exit(1);
    }
    println!("\ntoutes les clés listées sont présentes dans le trousseau.");
}

fn rotate_checklist() {
    println!(
        "Ordre de rotation (consoles web — toi seul)\n\
         \n\
         P0 1. Anthropic  sk-ant-usr-…0QAA  (log Claude 230af90e)\n\
         P0 2. OpenAI/sk  sk-…rloN          (snippet Gmail / log Comptabilite)\n\
         P0 3. GitHub PAT github_pat_…iYKa  (navette/.env + Cursor History)\n\
         P1 4. JWT / secrets .env.local     (Wendyam, soulemanmoreau, soongtaaba)\n\
         P1 5. Stripe test OnTime           (.env.development)\n\
         P1 6. SSH id_ed25519               (vérifier passphrase + SAUVE-SOLO)\n\
         P2 7. JWT Songtaaba invites        (logs Claude 2026-12-01)\n\
         P2 8. Purger logs ~/.claude après rotation\n\
         \n\
         Rapport: Solo/prive/admin/audit-secrets.md\n"
    );
}

fn paths() {
    println!(
        "Chemins à risque (ne pas versionner)\n\
         - ~/.claude/projects/**/*.jsonl\n\
         - ~/Library/Application Support/Cursor/User/History/\n\
         - **/.env  **/.env.local  **/.env.development\n\
         - ~/.ssh/id_ed25519\n\
         - /Volumes/SAUVE-SOLO/sauve-*/ (ssh + .env)\n\
         - Solo/prive/admin/audit-secrets.md (ce rapport)\n"
    );
}

fn example_env() {
    println!(
        "# .env.example — versionnable\n\
         # Copier vers .env (gitignoré) via solo-secrets / Keychain — jamais de valeurs ici.\n\
         ANTHROPIC_API_KEY=\n\
         OPENAI_API_KEY=\n\
         GITHUB_TOKEN=\n\
         STRIPE_SECRET_KEY=\n\
         DATABASE_URL=\n"
    );
}

fn usage() {
    eprintln!(
        "solo-secrets — coffre Solo (Rust)\n\
         \n\
         Usage:\n\
           solo-secrets doctor\n\
           solo-secrets rotate-checklist\n\
           solo-secrets paths\n\
           solo-secrets example-env\n"
    );
}

fn main() {
    match env::args().nth(1).as_deref() {
        Some("doctor") => doctor(),
        Some("rotate-checklist") => rotate_checklist(),
        Some("paths") => paths(),
        Some("example-env") => example_env(),
        _ => {
            usage();
            exit(2);
        }
    }
}
