use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Talk,
    Mute,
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
    control_down: bool,
    cancelled: bool,
    talking: bool,
    pending_since: Option<Instant>,
}

impl Engine {
    pub fn new(hold_ms: u64) -> Self {
        Self {
            hold: Duration::from_millis(hold_ms.max(1)),
            control_down: false,
            cancelled: false,
            talking: false,
            pending_since: None,
        }
    }

    pub fn talking(&self) -> bool {
        self.talking
    }

    pub fn on_ptt_down(&mut self, now: Instant) {
        if self.control_down {
            return;
        }
        self.control_down = true;
        self.cancelled = false;
        self.pending_since = Some(now);
    }

    pub fn on_ptt_up(&mut self) -> Action {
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
}
