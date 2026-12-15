mod indicator;
mod tap;
mod volume;

use std::process::exit;
use std::time::{Duration, Instant};

use solo_ptt::engine::{Action, Engine, KeyKind, MicMode};
use solo_ptt::music::MusicDucker;
use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use serde::Deserialize;
use tap::{install_tap, probe, stop_main_loop, App, APP};
use volume::{get_input_volume, load_mode, save_mode, set_input_volume, VolumeGuard};

#[derive(Deserialize, Default)]
struct FileCfg {
    key: Option<String>,
    hold_ms: Option<u64>,
    beep: Option<bool>,
    talk_volume: Option<u8>,
    /// Coupure Spotify/Musique pendant le PTT (défaut true).
    pause_music: Option<bool>,
}

struct Cfg {
    key: KeyKind,
    hold_ms: u64,
    beep: bool,
    talk_volume: Option<u8>,
    pause_music: bool,
    mode: MicMode,
}

fn load_cfg(args: &[String]) -> Cfg {
    let path = volume::home().join("Solo/os/solo-ptt.toml");
    let file: FileCfg = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| toml::from_str(&s).ok())
        .unwrap_or_default();
    let mut key = file
        .key
        .as_deref()
        .and_then(KeyKind::parse)
        .unwrap_or(KeyKind::LeftControl);
    let mut hold_ms = file.hold_ms.unwrap_or(150);
    let mut beep_on = file.beep.unwrap_or(true);
    let mut mode = load_mode();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--key" | "-k" => {
                if let Some(v) = args.get(i + 1).and_then(|s| KeyKind::parse(s)) {
                    key = v;
                    i += 1;
                }
            }
            "--hold-ms" => {
                if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    hold_ms = v;
                    i += 1;
                }
            }
            "--fn" => key = KeyKind::Fn,
            "--no-beep" => beep_on = false,
            "--private" | "--prive" => mode = MicMode::Private,
            "--public" => mode = MicMode::Public,
            _ => {}
        }
        i += 1;
    }
    Cfg {
        key,
        hold_ms,
        beep: beep_on,
        talk_volume: file.talk_volume,
        pause_music: file.pause_music.unwrap_or(true),
        mode,
    }
}

fn usage() {
    eprintln!(
        "solo-ptt — talkie-walkie local (Control gauche)\n\
         \n\
         solo-ptt                 Control gauche maintenu\n\
         solo-ptt --fn            fn/globe (touche tout en bas à gauche du MBP)\n\
         solo-ptt --hold-ms 150\n\
         solo-ptt --public | --private\n\
         solo-ptt test\n\
         solo-ptt test-music   détection process + logique (sans AppleEvents)\n\
         Raccourci mode : Cmd+Shift+M (laisse Control gauche au PTT)\n\
         \n\
         Config : ~/Solo/os/solo-ptt.toml  (key = \"left_control\" | \"fn\")\n\
         pause_music = true|false  (coupure Spotify/Musique au PTT)\n\
         MacBook Pro M2 : fn/globe en bas à gauche, Control juste à droite."
    );
}

fn run_test_music() -> i32 {
    let running = solo_ptt::music::running_players_pgrep();
    println!("process_detectes={running:?}");
    let states = [
        (
            solo_ptt::music::Player::Spotify,
            solo_ptt::music::PlayerState::Playing,
        ),
        (
            solo_ptt::music::Player::Music,
            solo_ptt::music::PlayerState::PausedOrStopped,
        ),
    ];
    let pause = solo_ptt::music::decide_pause(&states);
    let resume = solo_ptt::music::decide_resume(&pause);
    println!("decide_pause_playing_spotify={pause:?}");
    println!("decide_resume={resume:?}");
    let none = solo_ptt::music::decide_pause(&[(
        solo_ptt::music::Player::Spotify,
        solo_ptt::music::PlayerState::PausedOrStopped,
    )]);
    println!("decide_pause_already_paused={none:?}");
    if pause != vec![solo_ptt::music::Player::Spotify] || !none.is_empty() {
        eprintln!("FAIL logique musique");
        return 1;
    }
    let sample_err = "Not authorized to send Apple events to Spotify. (-1743)";
    println!(
        "automation_error_detect={}",
        solo_ptt::music::is_automation_error(sample_err)
    );
    println!(
        "note=AppleScript Spotify/Musique non appelé ici (évite dialogue Automatisation).\n\
         Blocage typique si la coupure ne marche pas : Automatisation SoloPtt → Spotify absente (−1744/−1743).\n\
         App SoloPtt actuelle : non signée — après rebuild, codesign ad-hoc puis re-cocher Automatisation.\n\
         {}",
        solo_ptt::music::automation_help()
    );
    println!("OK");
    0
}

fn run_test() -> i32 {
    let orig = match get_input_volume() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("volume: {e}");
            return 1;
        }
    };
    println!("volume_origine={orig}");
    let restore = || {
        let _ = set_input_volume(orig);
    };

    if set_input_volume(0).is_err() {
        restore();
        eprintln!("mute fail");
        return 1;
    }
    let muted = get_input_volume().unwrap_or(255);
    println!("apres_mute={muted}");

    if set_input_volume(orig).is_err() {
        restore();
        return 1;
    }
    let back = get_input_volume().unwrap_or(255);
    println!("apres_restore={back}");

    let t0 = Instant::now();
    let mut e = Engine::new(150);
    e.on_ptt_down(t0);
    let a1 = e.tick(t0 + Duration::from_millis(149));
    let a2 = e.tick(t0 + Duration::from_millis(150));
    let a3 = e.on_ptt_up();
    println!("delay_149={a1:?} delay_150={a2:?} release={a3:?}");

    let mut e2 = Engine::new(150);
    e2.on_ptt_down(t0);
    let c = e2.on_other_input();
    let late = e2.tick(t0 + Duration::from_millis(400));
    println!("cancel_other={c:?} after_cancel={late:?}");

    match probe() {
        Ok(()) => println!("tap=ok"),
        Err(e) => println!("tap=bloque {e}"),
    }

    restore();
    let final_v = get_input_volume().unwrap_or(255);
    println!("volume_final={final_v}");
    if back != orig || final_v != orig {
        eprintln!("FAIL restore orig={orig} back={back} final={final_v}");
        return 1;
    }
    if a2 != Action::Talk || a3 != Action::Mute || late != Action::None || a1 != Action::None {
        eprintln!("FAIL états");
        return 1;
    }
    println!("OK");
    0
}

fn run_test_hold() -> i32 {
    let orig = match get_input_volume() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let restore = || {
        let _ = set_input_volume(orig);
    };
    let guard = match VolumeGuard::acquire(None) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            restore();
            return 1;
        }
    };
    *APP.lock().unwrap() = Some(App {
        engine: Engine::new(150),
        key: KeyKind::LeftControl,
        guard,
        beep: false,
        music: MusicDucker::new(false),
    });
    if let Err(e) = install_tap() {
        eprintln!("{e}");
        restore();
        return 1;
    }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(80));
        tap::post_left_control(true);
        std::thread::sleep(Duration::from_millis(250));
        tap::post_left_control(false);
    });
    tap::run_loop_seconds(0.6);
    let talking = APP
        .lock()
        .unwrap()
        .as_ref()
        .map(|a| a.engine.talking())
        .unwrap_or(true);
    let mid = get_input_volume().unwrap_or(255);
    if let Some(mut app) = APP.lock().unwrap().take() {
        let _ = app.guard.release();
    }
    let fin = get_input_volume().unwrap_or(255);
    println!("hold_talking_after={talking} volume_during_or_after={mid} volume_final={fin} orig={orig}");
    restore();
    let fin2 = get_input_volume().unwrap_or(255);
    println!("volume_restored={fin2}");
    if fin2 != orig {
        eprintln!("FAIL restore");
        return 1;
    }
    0
}

fn run_app(cfg: Cfg) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("thread principal requis")?;
    let mut guard = VolumeGuard::acquire(cfg.talk_volume)?;
    save_mode(cfg.mode);
    if cfg.mode == MicMode::Private {
        let _ = guard.talk();
    }
    println!(
        "solo-ptt · {} · {} · délai {} ms · volume d'origine {} · pause_music={}",
        cfg.mode.label(),
        cfg.key.label(),
        cfg.hold_ms,
        guard.original(),
        cfg.pause_music
    );
    solo_ptt::music::warn_startup(cfg.pause_music);

    indicator::install(mtm);
    indicator::show_state(cfg.mode, cfg.mode == MicMode::Private);

    *APP.lock().unwrap() = Some(App {
        engine: Engine::with_mode(cfg.hold_ms, cfg.mode),
        key: cfg.key,
        guard,
        beep: cfg.beep,
        music: MusicDucker::new(cfg.pause_music),
    });

    install_tap()?;

    let _ = ctrlc::set_handler(|| {
        if let Some(app) = APP.lock().unwrap().as_mut() {
            let _ = app.guard.release();
        }
        stop_main_loop();
    });

    NSApplication::sharedApplication(mtm).run();
    if let Some(mut app) = APP.lock().unwrap().take() {
        let _ = app.guard.release();
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help" || a == "help") {
        usage();
        return;
    }
    match args.first().map(|s| s.as_str()) {
        Some("test") => exit(run_test()),
        Some("test-hold") => exit(run_test_hold()),
        Some("test-music") => exit(run_test_music()),
        _ => {}
    }
    let cfg = load_cfg(&args);
    if let Err(e) = run_app(cfg) {
        eprintln!("{e}");
        exit(1);
    }
}
