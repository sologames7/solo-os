//! solo-level-ingest — fiches chapitre Solo Leveling (Rust).
//! Écrit uniquement dans Solo/prive/savoir/solo-leveling (second cerveau).

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::exit;

fn root() -> PathBuf {
    env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Solo/prive/savoir/solo-leveling"))
        .expect("HOME")
}

fn template() -> PathBuf {
    root().join("TEMPLATE-chapitre.md")
}

fn pad_ch(n: u32) -> String {
    format!("ch{n:03}")
}

fn arc_dir(slug: &str) -> PathBuf {
    root().join("arcs").join(slug)
}

fn new_chapter(slug: &str, ch: u32) -> io::Result<PathBuf> {
    let dir = arc_dir(slug).join("chapitres");
    fs::create_dir_all(&dir)?;
    let out = dir.join(format!("{}.md", pad_ch(ch)));
    if out.exists() {
        eprintln!("existe déjà : {}", out.display());
        exit(1);
    }
    let tpl = fs::read_to_string(template())?;
    let filled = tpl
        .replace("Chapitre NNN", &format!("Chapitre {ch:03}"))
        .replace("NNN", &format!("{ch:03}"))
        .replace("[nom dossier arc]", slug);
    fs::write(&out, filled)?;
    Ok(out)
}

fn list_arcs() -> io::Result<()> {
    let arcs = root().join("arcs");
    if !arcs.is_dir() {
        eprintln!("manque {}", arcs.display());
        exit(1);
    }
    let mut names: Vec<_> = fs::read_dir(arcs)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    for n in names {
        println!("{n}");
    }
    Ok(())
}

fn doctor() -> io::Result<()> {
    let checks = [
        root(),
        root().join("README.md"),
        template(),
        root().join("arcs"),
    ];
    for p in checks {
        println!("{} {}", if p.exists() { "OK" } else { "--" }, p.display());
    }
  let n_arcs = fs::read_dir(root().join("arcs"))?.count();
    println!("arcs: {n_arcs}");
    Ok(())
}

fn usage() {
    eprintln!(
        "solo-level-ingest — fiches Solo Leveling (privé)\n\
         \n\
         Usage:\n\
           solo-level-ingest doctor\n\
           solo-level-ingest list-arcs\n\
           solo-level-ingest new <arc-slug> <numéro>\n\
         \n\
         Exemple:\n\
           solo-level-ingest new 01-donjon-rang-d 2\n"
    );
}

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("doctor") => {
            if doctor().is_err() {
                exit(1);
            }
        }
        Some("list-arcs") => {
            if list_arcs().is_err() {
                exit(1);
            }
        }
        Some("new") => {
            let slug = args.next().unwrap_or_default();
            let num: u32 = args
                .next()
                .unwrap_or_default()
                .parse()
                .unwrap_or_else(|_| {
                    eprintln!("numéro de chapitre invalide");
                    exit(2);
                });
            if slug.is_empty() {
                eprintln!("usage: solo-level-ingest new <arc-slug> <num>");
                exit(2);
            }
            match new_chapter(&slug, num) {
                Ok(p) => println!("{}", p.display()),
                Err(e) => {
                    eprintln!("{e}");
                    exit(1);
                }
            }
        }
        _ => {
            usage();
            exit(2);
        }
    }
}