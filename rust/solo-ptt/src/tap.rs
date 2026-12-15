//! Écoute flagsChanged (modificateur seul) via CGEventTap.

use std::ffi::c_void;
use std::sync::Mutex;
use std::time::Instant;

use solo_ptt::engine::{Action, Engine, KeyKind, MicMode};
use solo_ptt::music::MusicDucker;
use crate::indicator;
use crate::volume::{beep, beep_mode, save_mode, VolumeGuard};

const KEY_M: u16 = 46;

const K_CG_SESSION_EVENT_TAP: u32 = 1;
const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;
const K_CG_EVENT_KEY_DOWN: u32 = 10;
const K_CG_EVENT_FLAGS_CHANGED: u32 = 12;
const K_CG_EVENT_LEFT_MOUSE_DOWN: u32 = 1;
const K_CG_EVENT_RIGHT_MOUSE_DOWN: u32 = 3;
const K_CG_EVENT_OTHER_MOUSE_DOWN: u32 = 25;
const K_CG_KEYBOARD_EVENT_KEYCODE: u32 = 9;

const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_OPTION: u64 = 0x0008_0000;
const FLAG_COMMAND: u64 = 0x0010_0000;
const FLAG_FN: u64 = 0x0080_0000;
const FLAG_LEFT_CTRL: u64 = 0x0000_0001;

#[repr(C)]
struct Opaque {
    _private: [u8; 0],
}
type CFMachPortRef = *mut Opaque;
type CFRunLoopSourceRef = *mut Opaque;
type CFRunLoopRef = *mut Opaque;
type CFRunLoopTimerRef = *mut Opaque;
type CFAllocatorRef = *const c_void;
type CFStringRef = *const c_void;
type CGEventTapProxy = *mut c_void;
type CGEventRef = *mut c_void;

type CGEventTapCallBack = extern "C" fn(
    proxy: CGEventTapProxy,
    etype: u32,
    event: CGEventRef,
    user: *mut c_void,
) -> CGEventRef;

type CFRunLoopTimerCallBack =
    extern "C" fn(timer: CFRunLoopTimerRef, info: *mut c_void);

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventCreateKeyboardEvent(source: *mut c_void, virtual_key: u16, key_down: bool) -> CGEventRef;
    fn CGEventSetType(event: CGEventRef, etype: u32);
    fn CGEventSetFlags(event: CGEventRef, flags: u64);
    fn CGEventPost(tap: u32, event: CGEventRef);
    fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
    fn CGEventSourceCreate(state_id: u32) -> *mut c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFMachPortCreateRunLoopSource(
        allocator: CFAllocatorRef,
        port: CFMachPortRef,
        order: i64,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopGetMain() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopTimerCreate(
        allocator: CFAllocatorRef,
        fire_date: f64,
        interval: f64,
        flags: u64,
        order: i64,
        callout: CFRunLoopTimerCallBack,
        ctx: *mut CFRunLoopTimerContext,
    ) -> CFRunLoopTimerRef;
    fn CFRunLoopAddTimer(rl: CFRunLoopRef, timer: CFRunLoopTimerRef, mode: CFStringRef);
    fn CFAbsoluteTimeGetCurrent() -> f64;
    fn CFRunLoopStop(rl: CFRunLoopRef);
    fn CFRunLoopRunInMode(mode: CFStringRef, seconds: f64, return_after: bool) -> i32;
    fn CFRelease(cf: *const c_void);
    static kCFRunLoopCommonModes: CFStringRef;
    static kCFRunLoopDefaultMode: CFStringRef;
}

#[repr(C)]
struct CFRunLoopTimerContext {
    version: i64,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    copy_desc: *const c_void,
}

pub struct App {
    pub engine: Engine,
    pub key: KeyKind,
    pub guard: VolumeGuard,
    pub beep: bool,
    pub music: MusicDucker,
}

pub static APP: Mutex<Option<App>> = Mutex::new(None);

fn mask(bit: u32) -> u64 {
    1u64 << bit
}

fn extra_mods(key: KeyKind, flags: u64) -> bool {
    let shift = flags & FLAG_SHIFT != 0;
    let opt = flags & FLAG_OPTION != 0;
    let cmd = flags & FLAG_COMMAND != 0;
    match key {
        KeyKind::LeftControl => shift || opt || cmd || flags & FLAG_FN != 0,
        KeyKind::Fn => shift || opt || cmd || flags & FLAG_CONTROL != 0,
    }
}

fn ptt_edge(key: KeyKind, keycode: u16, flags: u64) -> Option<bool> {
    if keycode != key.keycode() {
        return None;
    }
    match key {
        KeyKind::LeftControl => Some(flags & FLAG_CONTROL != 0),
        KeyKind::Fn => Some(flags & FLAG_FN != 0),
    }
}

fn apply_locked(app: &mut App, action: Action) {
    // Musique seulement en Public (PTT), pas au bascule Privé/Public.
    let duck = app.engine.mode() == MicMode::Public;
    match action {
        Action::Talk => {
            if duck {
                app.music.on_talk();
            }
            let _ = app.guard.talk();
            if app.beep && duck {
                beep(true);
            }
            indicator::show_state(app.engine.mode(), app.engine.talking());
            eprintln!("{} · En écoute", app.engine.mode().label());
        }
        Action::Mute => {
            let _ = app.guard.mute();
            if duck {
                app.music.on_mute();
            }
            if app.beep && duck {
                beep(false);
            }
            indicator::show_state(app.engine.mode(), app.engine.talking());
            eprintln!("{} · En pause", app.engine.mode().label());
        }
        Action::None => {}
    }
}

fn apply_mode_change(app: &mut App, action: Action) {
    if action == Action::None {
        return;
    }
    save_mode(app.engine.mode());
    if app.beep {
        beep_mode(app.engine.mode());
    }
    apply_locked(app, action);
}

pub fn request_toggle() {
    let mut slot = APP.lock().unwrap();
    let Some(app) = slot.as_mut() else {
        return;
    };
    let action = app.engine.toggle_mode();
    apply_mode_change(app, action);
}

pub fn request_set_mode(mode: MicMode) {
    let mut slot = APP.lock().unwrap();
    let Some(app) = slot.as_mut() else {
        return;
    };
    let action = app.engine.set_mode(mode);
    apply_mode_change(app, action);
}

fn is_mode_hotkey(keycode: u16, flags: u64) -> bool {
    let cmd = flags & FLAG_COMMAND != 0;
    let shift = flags & FLAG_SHIFT != 0;
    let ctrl = flags & FLAG_CONTROL != 0;
    let opt = flags & FLAG_OPTION != 0;
    keycode == KEY_M && cmd && shift && !ctrl && !opt
}

extern "C" fn on_event(
    _proxy: CGEventTapProxy,
    etype: u32,
    event: CGEventRef,
    _user: *mut c_void,
) -> CGEventRef {
    if event.is_null() {
        return event;
    }
    let flags = unsafe { CGEventGetFlags(event) };
    let keycode = unsafe { CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) } as u16;
    let mut slot = APP.lock().unwrap();
    let Some(app) = slot.as_mut() else {
        return event;
    };
    let action = match etype {
        K_CG_EVENT_KEY_DOWN if is_mode_hotkey(keycode, flags) => {
            let a = app.engine.toggle_mode();
            apply_mode_change(app, a);
            return event;
        }
        K_CG_EVENT_FLAGS_CHANGED => match ptt_edge(app.key, keycode, flags) {
            Some(true) if extra_mods(app.key, flags) => {
                app.engine.on_ptt_down(Instant::now());
                app.engine.on_other_input()
            }
            Some(true) => {
                app.engine.on_ptt_down(Instant::now());
                Action::None
            }
            Some(false) => app.engine.on_ptt_up(),
            None if extra_mods(app.key, flags) => app.engine.on_other_input(),
            None => Action::None,
        },
        K_CG_EVENT_KEY_DOWN if keycode != app.key.keycode() => app.engine.on_other_input(),
        K_CG_EVENT_LEFT_MOUSE_DOWN
        | K_CG_EVENT_RIGHT_MOUSE_DOWN
        | K_CG_EVENT_OTHER_MOUSE_DOWN => app.engine.on_other_input(),
        _ => Action::None,
    };
    apply_locked(app, action);
    event
}

extern "C" fn on_tick(_timer: CFRunLoopTimerRef, _info: *mut c_void) {
    let mut slot = APP.lock().unwrap();
    let Some(app) = slot.as_mut() else {
        return;
    };
    let action = app.engine.tick(Instant::now());
    apply_locked(app, action);
}

pub fn stop_main_loop() {
    unsafe { CFRunLoopStop(CFRunLoopGetMain()) };
}

pub fn install_tap() -> Result<(), String> {
    let events = mask(K_CG_EVENT_FLAGS_CHANGED)
        | mask(K_CG_EVENT_KEY_DOWN)
        | mask(K_CG_EVENT_LEFT_MOUSE_DOWN)
        | mask(K_CG_EVENT_RIGHT_MOUSE_DOWN)
        | mask(K_CG_EVENT_OTHER_MOUSE_DOWN);
    let tap = unsafe {
        CGEventTapCreate(
            K_CG_SESSION_EVENT_TAP,
            K_CG_HEAD_INSERT_EVENT_TAP,
            K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
            events,
            on_event,
            std::ptr::null_mut(),
        )
    };
    if tap.is_null() {
        return Err(
            "CGEventTap refusé. Activer Surveillance de l'entrée pour SoloPtt (Réglages Système > Confidentialité et sécurité > Surveillance de l'entrée). Si ça bloque encore : Accessibilité, même panneau."
                .into(),
        );
    }
    unsafe {
        let src = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        if src.is_null() {
            return Err("source runloop tap absente".into());
        }
        CFRunLoopAddSource(CFRunLoopGetCurrent(), src, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
        let mut ctx = CFRunLoopTimerContext {
            version: 0,
            info: std::ptr::null_mut(),
            retain: std::ptr::null(),
            release: std::ptr::null(),
            copy_desc: std::ptr::null(),
        };
        let timer = CFRunLoopTimerCreate(
            std::ptr::null(),
            CFAbsoluteTimeGetCurrent() + 0.02,
            0.02,
            0,
            0,
            on_tick,
            &mut ctx,
        );
        if timer.is_null() {
            return Err("timer runloop absent".into());
        }
        CFRunLoopAddTimer(CFRunLoopGetCurrent(), timer, kCFRunLoopCommonModes);
    }
    Ok(())
}

pub fn post_left_control(down: bool) {
    unsafe {
        let src = CGEventSourceCreate(1);
        let ev = CGEventCreateKeyboardEvent(src, 59, down);
        if ev.is_null() {
            return;
        }
        CGEventSetType(ev, K_CG_EVENT_FLAGS_CHANGED);
        CGEventSetIntegerValueField(ev, K_CG_KEYBOARD_EVENT_KEYCODE, 59);
        CGEventSetFlags(ev, if down { FLAG_CONTROL | FLAG_LEFT_CTRL } else { 0 });
        CGEventPost(0, ev);
        CGEventPost(K_CG_SESSION_EVENT_TAP, ev);
        CFRelease(ev as *const c_void);
        if !src.is_null() {
            CFRelease(src as *const c_void);
        }
    }
}

pub fn run_loop_seconds(sec: f64) {
    unsafe {
        CFRunLoopRunInMode(kCFRunLoopDefaultMode, sec, false);
    }
}

pub fn probe() -> Result<(), String> {
    let tap = unsafe {
        CGEventTapCreate(
            K_CG_SESSION_EVENT_TAP,
            K_CG_HEAD_INSERT_EVENT_TAP,
            K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
            mask(K_CG_EVENT_FLAGS_CHANGED),
            on_event,
            std::ptr::null_mut(),
        )
    };
    if tap.is_null() {
        Err(
            "Surveillance de l'entrée (Input Monitoring) manquante pour ce binaire / SoloPtt.app / Terminal"
                .into(),
        )
    } else {
        Ok(())
    }
}
