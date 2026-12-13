//! Solo Launch — remplacement Raycast par couches (Rust).
//! v0 : pas de hotkey global, pas de keylogger.
//!
//! Commandes :
//!   list              apps dans /Applications (+ ~/Applications)
//!   open <nom>        ouvre une app (match partiel)
//!   search <q>        fichiers sous ~/Solo (profondeur limitée)
//!   clip              sauve le presse-papiers → prive/savoir/clips
//!   clips             liste les clips récents
//!   doctor            vérifie le second cerveau
//!   snip              lance solo-snip (bouton capture)

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, exit};
use std::time::{SystemTime, UNIX_EPOCH};

const SEARCH_MAX_DEPTH: usize = 4;
const SEARCH_MAX_HITS: usize = 40;
const CLIPS_SHOW: usize = 20;

fn home() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .expect("HOME manquant")
}

fn clips_dir() -> PathBuf {
    home().join("Solo/prive/savoir/clips")
}

fn solo_root() -> PathBuf {
    home().join("Solo")
}

fn app_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/Applications"), home().join("Applications")];
    dirs.retain(|p| p.is_dir());
    dirs
}

fn collect_apps() -> io::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    for dir in app_dirs() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|x| x.to_str()) != Some("app") {
                continue;
            }
            let name = entry
                .file_name()
                .to_string_lossy()
                .trim_end_matches(".app")
                .to_string();
            out.push((name, path));
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    Ok(out)
}

fn list_apps() -> io::Result<()> {
    for (name, _) in collect_apps()? {
        println!("{name}");
    }
    Ok(())
}

fn open_app(query: &str) -> io::Result<()> {
    let q = query.to_lowercase();
    let apps = collect_apps()?;
    let exact = apps.iter().find(|(n, _)| n.eq_ignore_ascii_case(query));
    let hit = exact.or_else(|| {
        apps.iter()
            .find(|(n, _)| n.to_lowercase().contains(&q))
    });
    match hit {
        Some((name, path)) => {
            let status = Command::new("open").arg(path).status()?;
            if !status.success() {
                eprintln!("échec open {name}");
                exit(1);
            }
            println!("ouvert: {name}");
        }
        None => {
            eprintln!("aucune app pour « {query} »");
            exit(1);
        }
    }
    Ok(())
}

fn walk_search(dir: &Path, depth: usize, q: &str, hits: &mut Vec<PathBuf>) -> io::Result<()> {
    if hits.len() >= SEARCH_MAX_HITS || depth > SEARCH_MAX_DEPTH {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entry in entries.flatten() {
        if hits.len() >= SEARCH_MAX_HITS {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        // Privé : on cherche bien dans Solo (y compris prive) en local ; rien n'est publié.
        if name == "node_modules" || name == ".git" || name == "target" {
            continue;
        }
        if name.contains(q) {
            hits.push(path.clone());
        }
        if path.is_dir() {
            walk_search(&path, depth + 1, q, hits)?;
        }
    }
    Ok(())
}

fn search_files(query: &str) -> io::Result<()> {
    let q = query.to_lowercase();
    if q.is_empty() {
        eprintln!("usage: solo-launch search <mot>");
        exit(2);
    }
    let root = solo_root();
    if !root.is_dir() {
        eprintln!("manque {}", root.display());
        exit(1);
    }
    let mut hits = Vec::new();
    walk_search(&root, 0, &q, &mut hits)?;
    if hits.is_empty() {
        println!("(aucun résultat sous Solo pour « {query} »)");
        return Ok(());
    }
    for p in hits {
        println!("{}", p.display());
    }
    Ok(())
}

fn save_clip() -> io::Result<()> {
    let out = Command::new("pbpaste").output()?;
    if !out.status.success() {
        eprintln!("pbpaste a échoué");
        exit(1);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    if text.trim().is_empty() {
        eprintln!("presse-papiers vide");
        exit(1);
    }
    let dir = clips_dir();
    fs::create_dir_all(&dir)?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("clip-{ts}.txt"));
    let mut f = fs::File::create(&path)?;
    f.write_all(text.as_bytes())?;
    println!("{}", path.display());
    Ok(())
}

fn list_clips() -> io::Result<()> {
    let dir = clips_dir();
    if !dir.is_dir() {
        println!("(pas encore de clips — lance `solo-launch clip`)");
        return Ok(());
    }
    let mut files: Vec<_> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("txt"))
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    for path in files.into_iter().take(CLIPS_SHOW) {
        let preview = fs::read_to_string(&path)
            .unwrap_or_default()
            .chars()
            .take(80)
            .collect::<String>()
            .replace('\n', " ");
        println!("{}  {}", path.file_name().unwrap().to_string_lossy(), preview);
    }
    Ok(())
}

fn doctor() -> io::Result<()> {
    let checks = [
        home().join("Solo/prive"),
        home().join("Solo/public"),
        home().join("Solo/os"),
        clips_dir(),
    ];
    for p in checks {
        let ok = p.exists();
        println!("{} {}", if ok { "OK" } else { "--" }, p.display());
        if !ok && p.ends_with("clips") {
            fs::create_dir_all(&p)?;
            println!("créé {}", p.display());
        }
    }
    let n_apps = collect_apps().map(|a| a.len()).unwrap_or(0);
    println!("apps visibles: {n_apps}");
    for name in ["solo-launch", "solo-ptt", "solo-snip"] {
        match find_solo_bin(name) {
            Some(p) => println!("OK bin {name} {}", p.display()),
            None => println!("-- bin {name}"),
        }
    }
    Ok(())
}

fn find_solo_bin(name: &str) -> Option<PathBuf> {
    let mut cands = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            cands.push(dir.join(name));
            cands.push(dir.join(format!("../../{name}/target/release/{name}")));
        }
    }
    cands.push(home().join("Solo/os/bin").join(name));
    cands.push(home().join(format!("Solo/os/rust/{name}/target/release/{name}")));
    let app = match name {
        "solo-ptt" => Some("SoloPtt.app"),
        "solo-snip" => Some("SoloSnip.app"),
        _ => None,
    };
    if let Some(app) = app {
        cands.push(
            home()
                .join("Applications")
                .join(app)
                .join("Contents/MacOS")
                .join(name),
        );
    }
    cands.into_iter().find(|p| p.is_file())
}

fn spawn_solo(name: &str) {
    match find_solo_bin(name) {
        Some(path) => match Command::new(&path).spawn() {
            Ok(_) => println!("{name} · {}", path.display()),
            Err(e) => {
                eprintln!("{name}: {e} ({})", path.display());
                exit(1);
            }
        },
        None => {
            eprintln!(
                "{name} introuvable. Compiler : cargo build --release --manifest-path ~/Solo/os/rust/{name}/Cargo.toml puis copier vers ~/Solo/os/bin/{name}"
            );
            exit(1);
        }
    }
}

fn usage() {
    eprintln!(
        "solo-launch — Rust, couche Raycast Solo\n\
         \n\
         Usage:\n\
           solo-launch list              liste les apps\n\
           solo-launch open <nom>        ouvre une app\n\
           solo-launch search <mot>      fichiers sous ~/Solo\n\
           solo-launch clip              sauve le presse-papiers\n\
           solo-launch clips             historique local (prive)\n\
           solo-launch doctor            vérifie le second cerveau\n\
           solo-launch snip              bouton capture annotée\n\
           solo-launch ptt               push-to-talk micro\n"
    );
}

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("list") => {
            if let Err(e) = list_apps() {
                eprintln!("{e}");
                exit(1);
            }
        }
        Some("open") => {
            let q = args.collect::<Vec<_>>().join(" ");
            if q.is_empty() {
                eprintln!("usage: solo-launch open <nom>");
                exit(2);
            }
            if let Err(e) = open_app(&q) {
                eprintln!("{e}");
                exit(1);
            }
        }
        Some("search") => {
            let q = args.collect::<Vec<_>>().join(" ");
            if let Err(e) = search_files(&q) {
                eprintln!("{e}");
                exit(1);
            }
        }
        Some("clip") => {
            if let Err(e) = save_clip() {
                eprintln!("{e}");
                exit(1);
            }
        }
        Some("clips") => {
            if let Err(e) = list_clips() {
                eprintln!("{e}");
                exit(1);
            }
        }
        Some("doctor") => {
            if let Err(e) = doctor() {
                eprintln!("{e}");
                exit(1);
            }
        }
        Some("snip") => spawn_solo("solo-snip"),
        Some("ptt") => spawn_solo("solo-ptt"),
        _ => {
            usage();
            exit(2);
        }
    }
}
