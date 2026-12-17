# egui-termux-x11-previewer

A lightweight, pure-Rust `egui` preview runner for **native Termux:X11** on Android (`aarch64-linux-android`).

Run and preview your `egui` UIs directly in Termux at native compilation speed—no `proot-distro` overhead, no C/Xlib header headaches, and no APK rebuilds required.

## Prerequisites (in Termux)
Install the Termux X11 and Mesa EGL packages and start the display server:
```bash
pkg install x11-repo
pkg install termux-x11-nightly mesa
termux-x11 :0 &
```

## Usage
Add `egui-termux-x11-previewer` as an optional dependency under a `preview` feature in your app's `Cargo.toml`:

```toml
[features]
default = ["preview"]
preview = ["dep:egui-termux-x11-previewer"]

[dependencies]
egui = "0.38"
egui-termux-x11-previewer = { git = "https://github.com", optional = true }
```

Call `egui_termux_x11_previewer::run` in your `src/main.rs`:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = MyAppState::default();
    egui_termux_x11_previewer::run(2.75, |ui| draw_ui(ui, &mut state))
}
```

