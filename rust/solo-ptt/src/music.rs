//! Coupure / reprise musique pendant le PTT (Spotify, Musique).
//! AppleScript sans `activate` : pas de focus. Reprend seulement si ça jouait.

use std::process::Command;
use std::sync::{Arc, Mutex};

/// Lecteur contrôlable en arrière-plan via AppleScript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    Spotify,
    Music,
}

impl Player {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Spotify => "Spotify",
            Self::Music => "Music",
        }
    }

    fn apple_name(self) -> &'static str {
        match self {
            Self::Spotify => "Spotify",
            // Nom localisé FR de l'app : « Musique », id AppleScript : Music
            Self::Music => "Music",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerState {
    Playing,
    PausedOrStopped,
    Unavailable,
}

/// Décide quels lecteurs mettre en pause (testable sans osascript).
pub fn decide_pause(states: &[(Player, PlayerState)]) -> Vec<Player> {
    states
        .iter()
        .filter(|(_, s)| *s == PlayerState::Playing)
        .map(|(p, _)| *p)
        .collect()
}

/// Reprend exactement ceux qu'on avait coupés (jamais un déjà en pause).
pub fn decide_resume(paused_from: &[Player]) -> Vec<Player> {
    paused_from.to_vec()
}

fn osascript(source: &str) -> Result<String, String> {
    let out = Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(source)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// État lecteur sans activer l'app. Échoue si Automatisation non accordée.
pub fn player_state(player: Player) -> PlayerState {
    let name = player.apple_name();
    let script = format!(
        r#"if application "{name}" is running then
  tell application "{name}"
    try
      return (player state as string)
    on error
      return "unavailable"
    end try
  end tell
else
  return "not_running"
end if"#
    );
    match osascript(&script) {
        Ok(s) => match s.to_ascii_lowercase().as_str() {
            "playing" => PlayerState::Playing,
            "paused" | "stopped" | "not_running" => PlayerState::PausedOrStopped,
            _ => PlayerState::Unavailable,
        },
        Err(_) => PlayerState::Unavailable,
    }
}

pub fn pause_player(player: Player) -> Result<(), String> {
    let name = player.apple_name();
    let script = format!(
        r#"if application "{name}" is running then
  tell application "{name}" to pause
end if"#
    );
    osascript(&script).map(|_| ())
}

pub fn play_player(player: Player) -> Result<(), String> {
    let name = player.apple_name();
    let script = format!(
        r#"if application "{name}" is running then
  tell application "{name}" to play
end if"#
    );
    osascript(&script).map(|_| ())
}

fn probe_all() -> Vec<(Player, PlayerState)> {
    vec![
        (Player::Spotify, player_state(Player::Spotify)),
        (Player::Music, player_state(Player::Music)),
    ]
}

/// Mémoire « jouait avant » pour une session PTT.
pub struct MusicDucker {
    enabled: bool,
    /// Lecteurs mis en pause au Talk ; à reprendre au Mute.
    resume: Arc<Mutex<Vec<Player>>>,
}

impl MusicDucker {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            resume: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Au début de la parole : mémorise qui joue, puis pause.
    pub fn on_talk(&self) {
        if !self.enabled {
            return;
        }
        let states = probe_all();
        let to_pause = decide_pause(&states);
        {
            let mut g = self.resume.lock().unwrap();
            *g = to_pause.clone();
        }
        for p in to_pause {
            if let Err(e) = pause_player(p) {
                eprintln!("solo-ptt · musique pause {} : {e}", p.as_str());
            } else {
                eprintln!("solo-ptt · musique en pause ({})", p.as_str());
            }
        }
    }

    /// À la fin de la parole : reprend seulement ce qui jouait avant.
    pub fn on_mute(&self) {
        if !self.enabled {
            return;
        }
        let to_resume = {
            let mut g = self.resume.lock().unwrap();
            let v = decide_resume(&g);
            g.clear();
            v
        };
        for p in to_resume {
            if let Err(e) = play_player(p) {
                eprintln!("solo-ptt · musique play {} : {e}", p.as_str());
            } else {
                eprintln!("solo-ptt · musique reprise ({})", p.as_str());
            }
        }
    }
}

/// Détection lecture seule des process (sans AppleEvents, sans focus).
pub fn running_players_pgrep() -> Vec<&'static str> {
    let mut out = Vec::new();
    if Command::new("/usr/bin/pgrep")
        .args(["-xq", "Spotify"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        out.push("Spotify");
    }
    // Music.app binaire s'appelle Music
    if Command::new("/usr/bin/pgrep")
        .args(["-xq", "Music"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        out.push("Music");
    }
    if Command::new("/usr/bin/pgrep")
        .args(["-xq", "Opera"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        out.push("Opera");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_only_playing() {
        let states = [
            (Player::Spotify, PlayerState::Playing),
            (Player::Music, PlayerState::PausedOrStopped),
        ];
        assert_eq!(decide_pause(&states), vec![Player::Spotify]);
    }

    #[test]
    fn pause_none_if_already_paused() {
        let states = [
            (Player::Spotify, PlayerState::PausedOrStopped),
            (Player::Music, PlayerState::Unavailable),
        ];
        assert!(decide_pause(&states).is_empty());
    }

    #[test]
    fn resume_only_what_we_paused() {
        assert_eq!(
            decide_resume(&[Player::Spotify]),
            vec![Player::Spotify]
        );
        assert!(decide_resume(&[]).is_empty());
    }

    #[test]
    fn both_playing_pauses_both() {
        let states = [
            (Player::Spotify, PlayerState::Playing),
            (Player::Music, PlayerState::Playing),
        ];
        assert_eq!(
            decide_pause(&states),
            vec![Player::Spotify, Player::Music]
        );
    }
}
