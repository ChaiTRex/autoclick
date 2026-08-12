// Initially written by me, Gemini, version 1.5, submodel Pro.

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

use enigo::{Button, Direction, Enigo, Mouse, Settings};
use objc2::{msg_send, rc::autoreleasepool, runtime::AnyClass};
use rdev::{listen, EventType, Key};
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

// Global state in the static data segment
static IS_CLICKING: AtomicBool = AtomicBool::new(false);

/// Directly queries macOS AppKit for the true hardware state of the Caps Lock LED.
fn is_caps_lock_on() -> bool {
    let ns_event = AnyClass::get(c"NSEvent").expect("NSEvent class not found");
    let flags: usize = unsafe { msg_send![ns_event, modifierFlags] };
    (flags & (1 << 16)) != 0
}

/// Overwrites the current terminal line universally across all emulators.
fn update_ui(message: &str) {
    // 1. \r moves cursor to column 0.
    // 2. "  " shifts text to the right by two spaces.
    // 3. {:<57} overwrites any previous text with the padded message.
    // 4. The final \r snaps the cursor back to column 0, parking it before the text.
    print!("\r  {:<57}\r", message);
    let _ = io::stdout().flush();
}

fn main() {
    // 1. Initial State Check
    if is_caps_lock_on() {
        update_ui("Autoclicking is off. Press caps lock twice to turn it on.");
    } else {
        update_ui("Autoclicking is off. Press caps lock to turn it on.");
    }

    // Background thread for Enigo (hardware event generation)
    thread::spawn(|| {
        let mut enigo = Enigo::new(&Settings::default()).unwrap();

        loop {
            if IS_CLICKING.load(Ordering::Relaxed) {
                // Safely manage the macOS temporary objects via objc2
                autoreleasepool(|_| {
                    let _ = enigo.button(Button::Left, Direction::Click);
                });

                // 10ms for rapid clicking
                thread::sleep(Duration::from_millis(10));
            } else {
                thread::sleep(Duration::from_millis(50));
            }
        }
    });

    // Main thread for rdev (macOS strictly requires the CFRunLoop here)
    if let Err(error) = listen(|event| {
        match event.event_type {
            EventType::KeyPress(Key::CapsLock) | EventType::KeyRelease(Key::CapsLock) => {
                let state = is_caps_lock_on();
                IS_CLICKING.store(state, Ordering::Relaxed);
                
                if state {
                    update_ui("Autoclicking is on. Press caps lock to turn it off.");
                } else {
                    update_ui("Autoclicking is off. Press caps lock to turn it on.");
                }
            }
            _ => {} // Ignore all other inputs
        }
    }) {
        // Use a standard eprintln with a newline prefix to drop below our single UI line on exit
        eprintln!("\nError starting hotkey listener: {:?}", error);
    }
}
