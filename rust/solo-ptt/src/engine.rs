use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Talk,
    Mute,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicMode {
    /// Micro coupé sauf Control gauche maintenu (≥ 150 ms).
    Public,
    /// Micro toujours ouvert, écoute continue.
    Private,
}

impl MicMode {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "private" | "prive" | "privé" => Self::Private,
            _ => Self::Public,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Public => "Public",
            Self::Private => "Privé",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    LeftControl,
    Fn,
}

impl KeyKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "left_control" | "control" | "ctrl" | "lctrl" => Some(Self::LeftControl),
            "fn" | "globe" | "function" => Some(Self::Fn),
            _ => None,
        }
    }

    pub fn keycode(self) -> u16 {
        match self {
            Self::LeftControl => 59,
            Self::Fn => 63,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::LeftControl => "Control gauche",
            Self::Fn => "fn / globe",
        }
    }
}

pub struct Engine {
    hold: Duration,
    mode: MicMode,
    control_down: bool,
    cancelled: bool,
    talking: bool,
    pending_since: Option<Instant>,
}

impl Engine {
    pub fn new(hold_ms: u64) -> Self {
        Self::with_mode(hold_ms, MicMode::Public)
    }

    pub fn with_mode(hold_ms: u64, mode: MicMode) -> Self {
        Self {
            hold: Duration::from_millis(hold_ms.max(1)),
            mode,
            control_down: false,
            cancelled: false,
            talking: mode == MicMode::Private,
            pending_since: None,
        }
    }

    pub fn mode(&self) -> MicMode {
        self.mode
    }

    pub fn talking(&self) -> bool {
        self.talking
    }

    pub fn set_mode(&mut self, mode: MicMode) -> Action {
        if self.mode == mode {
            return Action::None;
        }
        self.mode = mode;
        self.control_down = false;
        self.cancelled = false;
        self.pending_since = None;
        match mode {
            MicMode::Private => {
                self.talking = true;
                Action::Talk
            }
            MicMode::Public => {
                self.talking = false;
                Action::Mute
            }
        }
    }

    pub fn toggle_mode(&mut self) -> Action {
        match self.mode {
            MicMode::Public => self.set_mode(MicMode::Private),
            MicMode::Private => self.set_mode(MicMode::Public),
        }
    }

    pub fn on_ptt_down(&mut self, now: Instant) {
        if self.mode != MicMode::Public {
            return;
        }
        if self.control_down {
            return;
        }
        self.control_down = true;
        self.cancelled = false;
        self.pending_since = Some(now);
    }

    pub fn on_ptt_up(&mut self) -> Action {
        if self.mode != MicMode::Public {
            self.control_down = false;
            self.pending_since = None;
            self.cancelled = false;
            return Action::None;
        }
        self.control_down = false;
        self.pending_since = None;
        self.cancelled = false;
        if self.talking {
            self.talking = false;
            Action::Mute
        } else {
            Action::None
        }
    }

    /// Autre touche, clic, ou modificateur en plus (Ctrl+C, Ctrl+clic…).
    pub fn on_other_input(&mut self) -> Action {
        if self.mode != MicMode::Public {
            return Action::None;
        }
        if !self.control_down {
            return Action::None;
        }
        self.cancelled = true;
        self.pending_since = None;
        if self.talking {
            self.talking = false;
            Action::Mute
        } else {
            Action::None
        }
    }

    pub fn tick(&mut self, now: Instant) -> Action {
        if self.mode != MicMode::Public {
            return Action::None;
        }
        if self.cancelled || self.talking || !self.control_down {
            return Action::None;
        }
        if let Some(t0) = self.pending_since {
            if now.saturating_duration_since(t0) >= self.hold {
                self.talking = true;
                self.pending_since = None;
                return Action::Talk;
            }
        }
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_then_talk_then_release() {
        let mut e = Engine::new(150);
        let t0 = Instant::now();
        e.on_ptt_down(t0);
        assert_eq!(e.tick(t0 + Duration::from_millis(149)), Action::None);
        assert_eq!(e.tick(t0 + Duration::from_millis(150)), Action::Talk);
        assert_eq!(e.on_ptt_up(), Action::Mute);
    }

    #[test]
    fn other_key_cancels() {
        let mut e = Engine::new(150);
        let t0 = Instant::now();
        e.on_ptt_down(t0);
        assert_eq!(e.on_other_input(), Action::None);
        assert_eq!(e.tick(t0 + Duration::from_millis(300)), Action::None);
        assert_eq!(e.on_ptt_up(), Action::None);
    }

    #[test]
    fn tap_shorter_than_150ms_is_ignored() {
        let mut e = Engine::new(150);
        let t0 = Instant::now();
        e.on_ptt_down(t0);
        assert_eq!(e.tick(t0 + Duration::from_millis(80)), Action::None);
        assert_eq!(e.on_ptt_up(), Action::None);
        assert!(!e.talking());
    }

    #[test]
    fn left_control_is_keycode_59() {
        assert_eq!(KeyKind::LeftControl.keycode(), 59);
        assert_eq!(KeyKind::parse("control"), Some(KeyKind::LeftControl));
        assert_eq!(KeyKind::parse("fn"), Some(KeyKind::Fn));
        assert_eq!(KeyKind::Fn.keycode(), 63);
    }

    #[test]
    fn default_is_public_safer() {
        let e = Engine::new(150);
        assert_eq!(e.mode(), MicMode::Public);
        assert!(!e.talking());
        assert_eq!(MicMode::parse("nope"), MicMode::Public);
    }

    #[test]
    fn private_keeps_mic_open_and_ignores_ptt() {
        let mut e = Engine::new(150);
        let t0 = Instant::now();
        assert_eq!(e.set_mode(MicMode::Private), Action::Talk);
        assert!(e.talking());
        e.on_ptt_down(t0);
        assert_eq!(e.tick(t0 + Duration::from_millis(200)), Action::None);
        assert_eq!(e.on_ptt_up(), Action::None);
        assert!(e.talking());
        assert_eq!(e.mode(), MicMode::Private);
    }

    #[test]
    fn toggle_private_then_public_mutes() {
        let mut e = Engine::new(150);
        assert_eq!(e.toggle_mode(), Action::Talk);
        assert_eq!(e.mode(), MicMode::Private);
        assert_eq!(e.toggle_mode(), Action::Mute);
        assert_eq!(e.mode(), MicMode::Public);
        assert!(!e.talking());
    }

    #[test]
    fn public_ptt_150ms_still_after_mode_roundtrip() {
        let mut e = Engine::new(150);
        e.set_mode(MicMode::Private);
        e.set_mode(MicMode::Public);
        let t0 = Instant::now();
        e.on_ptt_down(t0);
        assert_eq!(e.tick(t0 + Duration::from_millis(149)), Action::None);
        assert_eq!(e.tick(t0 + Duration::from_millis(150)), Action::Talk);
        assert_eq!(e.on_ptt_up(), Action::Mute);
    }
}
