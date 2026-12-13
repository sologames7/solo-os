use std::cell::RefCell;

use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSImage, NSStatusBar, NSStatusItem,
    NSVariableStatusItemLength,
};
use objc2_foundation::NSString;

/// Reste sur le thread principal (runloop AppKit). Pas de Send.
pub struct MenuDot {
    item: objc2::rc::Retained<NSStatusItem>,
    mtm: MainThreadMarker,
}

thread_local! {
    static DOT: RefCell<Option<MenuDot>> = const { RefCell::new(None) };
}

impl MenuDot {
    pub fn attach(mtm: MainThreadMarker) -> Self {
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        let bar = NSStatusBar::systemStatusBar();
        let item = bar.statusItemWithLength(NSVariableStatusItemLength);
        Self { item, mtm }
    }

    pub fn set_talking(&self, talking: bool) {
        let name = if talking {
            "NSStatusAvailable"
        } else {
            "NSStatusUnavailable"
        };
        let tip = if talking {
            "solo-ptt · En écoute"
        } else {
            "solo-ptt · En pause"
        };
        let img = NSImage::imageNamed(&NSString::from_str(name));
        if let Some(btn) = self.item.button(self.mtm) {
            btn.setImage(img.as_deref());
            btn.setToolTip(Some(&NSString::from_str(tip)));
        }
    }
}

pub fn install(mtm: MainThreadMarker) {
    let dot = MenuDot::attach(mtm);
    dot.set_talking(false);
    DOT.with(|c| *c.borrow_mut() = Some(dot));
}

pub fn show_talking(talking: bool) {
    DOT.with(|c| {
        if let Some(dot) = c.borrow().as_ref() {
            dot.set_talking(talking);
        }
    });
}
