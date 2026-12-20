use egui::{
    Event as E, Key, Modifiers, MouseWheelUnit, PointerButton, TouchDeviceId, TouchId,
    TouchPhase, pos2, vec2,
};

use x11rb::protocol::{Event, xproto::*};

pub struct Keymap {
    pub min_kc: u8,
    pub max_kc: u8,
    pub syms_per_kc: usize,
    pub keysyms: Vec<u32>,
}

pub fn handle_x11_event(
    ev: Event,
    wm_delete: u32,
    w: &mut u16,
    h: &mut u16,
    scale: f32,
    keymap: &Keymap,
    events: &mut Vec<E>,
) -> bool {
    match ev {
        Event::ClientMessage(e) if e.data.as_data32()[0] == wm_delete => return true,
        Event::ConfigureNotify(e) => (*w, *h) = (e.width, e.height),
        Event::MotionNotify(e) => {
            events.push(E::PointerMoved(pos2(e.event_x as f32, e.event_y as f32) / scale));
        }
        Event::ButtonPress(e) | Event::ButtonRelease(e) => {
            let pressed = e.response_type & 0x7f == BUTTON_PRESS_EVENT;
            let pos = pos2(e.event_x as f32, e.event_y as f32) / scale;
            match e.detail {
                1 => events.push(E::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }),
                4 if pressed => events.push(E::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(0.0, 40.0),
                    phase: TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                    source: egui::MouseWheelSource::Unknown,
                }),
                5 if pressed => events.push(E::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(0.0, -40.0),
                    phase: TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                    source: egui::MouseWheelSource::Unknown,
                }),
                _ => {}
            }
        }
        Event::XinputTouchBegin(e) => {
            let pos = pos2(e.event_x as f32 / 65536.0, e.event_y as f32 / 65536.0) / scale;
            events.push(E::Touch {
        device_id: TouchDeviceId(e.deviceid as u64),
                id: TouchId(e.detail as u64),
                phase: TouchPhase::Start,
                pos,
                force: None,
            });
            events.push(E::PointerMoved(pos));
            events.push(E::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            });
        }
        Event::XinputTouchUpdate(e) => {
            let pos = pos2(e.event_x as f32 / 65536.0, e.event_y as f32 / 65536.0) / scale;
            events.push(E::Touch {
        device_id: TouchDeviceId(e.deviceid as u64),

                id: TouchId(e.detail as u64),
                phase: TouchPhase::Move,
                pos,
                force: None,
            });
        }
        Event::XinputTouchEnd(e) => {
            let pos = pos2(e.event_x as f32 / 65536.0, e.event_y as f32 / 65536.0) / scale;
            events.push(E::Touch {
        device_id: TouchDeviceId(e.deviceid as u64),
                id: TouchId(e.detail as u64),
                phase: TouchPhase::End,
                pos,
                force: None,
            });
            events.push(E::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            });
        }
        Event::KeyPress(e) | Event::KeyRelease(e) => {
            let pressed = e.response_type & 0x7f == KEY_PRESS_EVENT;
            let shift = (e.state.bits() & u16::from(KeyButMask::SHIFT)) != 0;
            let ctrl = (e.state.bits() & u16::from(KeyButMask::CONTROL)) != 0;
            if e.detail >= keymap.min_kc && e.detail <= keymap.max_kc && keymap.syms_per_kc > 0 {
                let base = (e.detail - keymap.min_kc) as usize * keymap.syms_per_kc;
                let sym = if shift && keymap.syms_per_kc > 1 && keymap.keysyms[base + 1] != 0 {
                    keymap.keysyms[base + 1]
                } else {
                    keymap.keysyms[base]
                };
                push_key_event(events, sym, pressed, shift, ctrl);
            }
        }
        _ => {}
    }
    false
}

fn sym_to_key(sym: u32) -> Option<Key> {
    match sym {
        0xff08 => Some(Key::Backspace),
        0xff09 => Some(Key::Tab),
        0xff0d => Some(Key::Enter),
        0xff1b => Some(Key::Escape),
        0xff51 => Some(Key::ArrowLeft),
        0xff52 => Some(Key::ArrowUp),
        0xff53 => Some(Key::ArrowRight),
        0xff54 => Some(Key::ArrowDown),
        0xffff => Some(Key::Delete),
        0x0020 => Some(Key::Space),
        0x0061..=0x007a => Key::from_name(&(sym as u8 as char).to_ascii_uppercase().to_string()),
        0x0041..=0x005a => Key::from_name(&(sym as u8 as char).to_string()),
        0x0030..=0x0039 => Key::from_name(&(sym as u8 as char).to_string()),
        _ => None,
    }
}

fn push_key_event(events: &mut Vec<E>, sym: u32, pressed: bool, shift: bool, ctrl: bool) {
    let modifiers = Modifiers { shift, ctrl, command: ctrl, ..Default::default() };
    if let Some(key) = sym_to_key(sym) {
        events.push(E::Key { key, physical_key: None, pressed, repeat: false, modifiers });
    }
    if pressed && !ctrl && (0x0020..=0x007e).contains(&sym) {
        if let Some(ch) = char::from_u32(sym) {
            events.push(E::Text(ch.to_string()));
        }
    }
}

