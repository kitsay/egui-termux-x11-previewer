# egui-termux-x11-previewer

A fast, zero-boilerplate `egui` UI previewer for **native Termux:X11** on Android (`aarch64-linux-android`).

Preview and iterate on your `egui` interfaces directly on your Android device at native compilation speed—without `proot-distro` I/O overhead, C/Xlib header issues, or full Android APK rebuilds.

## Features
- **Pure Rust X11 Connection:** Connects directly to Termux:X11 (`:0`) via its Unix socket using `x11rb`.
- **Hardware-Accelerated Rendering:** Uses Termux's Mesa EGL and OpenGL ES 2.0 (`egui_glow` + `khronos-egl`).
- **Mobile-Friendly Input:** Translates touch/pointer taps, scroll gestures, and hardware/soft keyboard events into `egui::Event`.
- **Android System Fonts:** Automatically loads `/system/fonts/Roboto-Regular.ttf` and Noto symbol fonts so text and icons render cleanly out of the box.
- **Single-Function API:** Keeps your UI code completely decoupled from windowing and rendering plumbing.

## Prerequisites (in Termux)
Install the Termux X11 repository, `termux-x11`, and `mesa`, then start the X11 server:

```bash
pkg update
pkg install x11-repo
pkg install termux-x11-nightly mesa
termux-x11 :0 &
```

*(Make sure the Termux:X11 Android app is installed and open.)*

## Installation
Add `egui-termux-x11-previewer` to your `Cargo.toml` (recommended as an optional dependency behind a `preview` feature so your Android APK build stays untouched):

```toml
[features]
default = ["preview"]
preview = ["dep:egui-termux-x11-previewer"]

[dependencies]
egui = "0.38"
egui-termux-x11-previewer = { version = "0.1.0", optional = true }
```

## Quick Start
Pass your UI scale factor and draw closure to `egui_termux_x11_previewer::run`:

```rust
use egui::{CentralPanel, RichText};

struct AppState {
    count: i32,
}

fn draw(ui: &mut egui::Ui, state: &mut AppState) {
    CentralPanel::default().show(ui, |ui| {
        ui.heading(RichText::new("Hello from Termux:X11!").size(24.0));
        if ui.button(format!("Count: {}", state.count)).clicked() {
            state.count += 1;
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = AppState { count: 0 };
    egui_termux_x11_previewer::run(2.75, |ui| draw(ui, &mut state))
}
```

Run your preview in Termux:
```bash
cargo run
```

### Accessing `egui::Context`
If your UI needs `&egui::Context` (for floating `egui::Window` modals, animations, or viewport queries), call `ui.ctx()` inside your `draw` function:

```rust
fn draw(ui: &mut egui::Ui, state: &mut AppState) {
    egui::Window::new("Modal").show(ui.ctx(), |ui| {
        ui.label("Floating window using ui.ctx()");
    });
}
```

## License
Licensed under the [MIT License](LICENSE).

