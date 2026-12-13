use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("HOME manquant")
}

use solo_ptt::engine::MicMode;

pub fn restore_path() -> PathBuf {
    home().join("Solo/os/runtime/solo-ptt.volume")
}

pub fn mode_path() -> PathBuf {
    home().join("Solo/os/runtime/solo-ptt.mode")
}

pub fn load_mode() -> MicMode {
    fs::read_to_string(mode_path())
        .map(|s| MicMode::parse(&s))
        .unwrap_or(MicMode::Public)
}

pub fn save_mode(mode: MicMode) {
    let p = mode_path();
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(p, format!("{}\n", mode.as_str()));
}

pub fn beep_mode(mode: MicMode) {
    let sound = match mode {
        MicMode::Private => "/System/Library/Sounds/Glass.aiff",
        MicMode::Public => "/System/Library/Sounds/Submarine.aiff",
    };
    let _ = Command::new("/usr/bin/afplay")
        .arg("-v")
        .arg("0.4")
        .arg(sound)
        .spawn();
}

pub fn get_input_volume() -> Result<u8, String> {
    let out = Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg("input volume of (get volume settings)")
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().into());
    }
    let s = String::from_utf8_lossy(&out.stdout);
    s.trim()
        .parse::<u8>()
        .map_err(|_| format!("volume illisible: {s}"))
}

pub fn set_input_volume(v: u8) -> Result<(), String> {
    let v = v.min(100);
    let status = Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(format!("set volume input volume {v}"))
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("osascript set volume a échoué".into())
    }
}

pub fn write_restore(v: u8) -> Result<(), String> {
    let p = restore_path();
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    fs::write(&p, format!("{v}\n")).map_err(|e| e.to_string())
}

pub fn take_restore() -> Option<u8> {
    let p = restore_path();
    let s = fs::read_to_string(&p).ok()?;
    let v = s.trim().parse().ok()?;
    let _ = fs::remove_file(&p);
    Some(v)
}

pub fn restore_if_stale() {
    if let Some(v) = take_restore() {
        let _ = set_input_volume(v);
        eprintln!("solo-ptt: volume d'entrée restauré ({v}) après arrêt brutal");
    }
}

pub struct VolumeGuard {
    original: u8,
    talk: u8,
    armed: bool,
}

impl VolumeGuard {
    pub fn acquire(talk_override: Option<u8>) -> Result<Self, String> {
        restore_if_stale();
        let original = get_input_volume()?;
        let talk = talk_override.unwrap_or(original).min(100);
        write_restore(original)?;
        set_input_volume(0)?;
        Ok(Self {
            original,
            talk,
            armed: true,
        })
    }

    pub fn original(&self) -> u8 {
        self.original
    }

    pub fn talk(&mut self) -> Result<(), String> {
        set_input_volume(self.talk)
    }

    pub fn mute(&mut self) -> Result<(), String> {
        set_input_volume(0)
    }

    pub fn release(&mut self) -> Result<(), String> {
        if !self.armed {
            return Ok(());
        }
        self.armed = false;
        let r = set_input_volume(self.original);
        let _ = fs::remove_file(restore_path());
        r
    }
}

impl Drop for VolumeGuard {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

pub fn beep(talking: bool) {
    let sound = if talking {
        "/System/Library/Sounds/Tink.aiff"
    } else {
        "/System/Library/Sounds/Pop.aiff"
    };
    let _ = Command::new("/usr/bin/afplay").arg("-v").arg("0.35").arg(sound).spawn();
}
