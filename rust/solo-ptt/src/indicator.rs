use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{NSObject, Sel};
use objc2::{define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEventModifierFlags, NSImage, NSMenu, NSMenuItem,
    NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::NSString;
use solo_ptt::engine::MicMode;

/// Reste sur le thread principal (runloop AppKit). Pas de Send.
pub struct MenuDot {
    item: Retained<NSStatusItem>,
    mtm: MainThreadMarker,
    _target: Retained<MenuTarget>,
}

thread_local! {
    static DOT: RefCell<Option<MenuDot>> = const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "SoloPttMenuTarget"]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(toggleMode:))]
        fn toggle_mode(&self, _sender: Option<&NSObject>) {
            crate::tap::request_toggle();
        }

        #[unsafe(method(choosePrivate:))]
        fn choose_private(&self, _sender: Option<&NSObject>) {
            crate::tap::request_set_mode(MicMode::Private);
        }

        #[unsafe(method(choosePublic:))]
        fn choose_public(&self, _sender: Option<&NSObject>) {
            crate::tap::request_set_mode(MicMode::Public);
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _sender: Option<&NSObject>) {
            crate::tap::stop_main_loop();
        }
    }
);

impl MenuTarget {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    action: Sel,
    target: &MenuTarget,
    key: &str,
) -> Retained<NSMenuItem> {
    let it = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc(),
            &NSString::from_str(title),
            Some(action),
            &NSString::from_str(key),
        )
    };
    unsafe { it.setTarget(Some(target)) };
    if !key.is_empty() {
        it.setKeyEquivalentModifierMask(
            NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
        );
    }
    it
}

impl MenuDot {
    pub fn attach(mtm: MainThreadMarker) -> Self {
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        let bar = NSStatusBar::systemStatusBar();
        let status = bar.statusItemWithLength(NSVariableStatusItemLength);
        let target = MenuTarget::new(mtm);
        let menu = NSMenu::new(mtm);
        menu.setTitle(&NSString::from_str("solo-ptt"));
        menu.addItem(&menu_item(
            mtm,
            "Mode Privé — micro ouvert",
            sel!(choosePrivate:),
            &target,
            "",
        ));
        menu.addItem(&menu_item(
            mtm,
            "Mode Public — push-to-talk",
            sel!(choosePublic:),
            &target,
            "",
        ));
        menu.addItem(&menu_item(
            mtm,
            "Basculer Privé/Public",
            sel!(toggleMode:),
            &target,
            "m",
        ));
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&menu_item(mtm, "Quitter", sel!(quit:), &target, ""));
        status.setMenu(Some(&menu));
        Self {
            item: status,
            mtm,
            _target: target,
        }
    }

    pub fn set_state(&self, mode: MicMode, talking: bool) {
        let (name, tip) = match mode {
            MicMode::Private => (
                "NSStatusPartiallyAvailable",
                "solo-ptt · Privé · micro ouvert",
            ),
            MicMode::Public if talking => ("NSStatusAvailable", "solo-ptt · Public · En écoute"),
            MicMode::Public => ("NSStatusUnavailable", "solo-ptt · Public · En pause"),
        };
        let img = NSImage::imageNamed(&NSString::from_str(name));
        if let Some(btn) = self.item.button(self.mtm) {
            btn.setImage(img.as_deref());
            btn.setTitle(&NSString::from_str(mode.label()));
            btn.setToolTip(Some(&NSString::from_str(tip)));
        }
    }
}

pub fn install(mtm: MainThreadMarker) {
    let dot = MenuDot::attach(mtm);
    dot.set_state(MicMode::Public, false);
    DOT.with(|c| *c.borrow_mut() = Some(dot));
}

pub fn show_state(mode: MicMode, talking: bool) {
    DOT.with(|c| {
        if let Some(dot) = c.borrow().as_ref() {
            dot.set_state(mode, talking);
        }
    });
}
