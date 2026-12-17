mod events;
mod fonts;

use egui::{Rect, vec2};
use egui_glow::glow::{self, HasContext};
use khronos_egl as egl;
use std::{
    os::unix::net::UnixStream,
    sync::Arc,
    thread::sleep,
    time::{Duration, Instant},
};
use x11rb::{
    COPY_DEPTH_FROM_PARENT,
    connection::Connection,
    protocol::xproto::*,
    rust_connection::{DefaultStream, RustConnection},
    wrapper::ConnectionExt as _,
};

/// Connects to Termux:X11 and runs the `egui` render loop.
///
/// # Note
/// **Do not edit or touch anything inside this function.** It acts as a static,
/// self-contained bridge between Termux:X11, Mesa EGL/OpenGL ES 2.0, and `egui`.
///
/// ## How It Works
/// 1. Accepts `draw_fn` (`FnMut(&mut egui::Ui)`) to render your application UI.
/// 2. Connects to the Termux:X11 display server (`:0`) via its Unix socket.
/// 3. Calls [`events::handle_x11_event`] to translate X11 input into [`egui::Event`] items.
/// 4. Calls [`fonts::load_android_fonts`] to load Android system fonts into `egui`.
///
/// ## Accessing [`egui::Context`]
/// If your app ever needs [`egui::Context`] (for floating windows, animations, or global
/// viewport state), simply call `ui.ctx()` inside your `draw` function:
///
/// ```ignore
/// pub fn draw(ui: &mut egui::Ui, s: &mut State) {
///     let ctx = ui.ctx();
///     // ...
/// }
/// ```
pub fn run<F>(scale: f32, mut draw_fn: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&mut egui::Ui),
{
    let prefix = std::env::var("PREFIX")?;
    let socket = UnixStream::connect(format!("{prefix}/tmp/.X11-unix/X0"))
        .map_err(|_| "Cannot connect to Termux:X11. Run `termux-x11 :0 &` first.")?;
    let (stream, _) = DefaultStream::from_unix_stream(socket)?;
    let conn = RustConnection::connect_to_stream(stream, 0)?;
    let setup = conn.setup();
    let screen = &setup.roots[0];
    let (mut w, mut h) = (screen.width_in_pixels, screen.height_in_pixels);

    let min_kc = setup.min_keycode;
    let max_kc = setup.max_keycode;
    let kmap = conn.get_keyboard_mapping(min_kc, max_kc - min_kc + 1)?.reply()?;
    let keymap = events::Keymap {
        min_kc,
        max_kc,
        syms_per_kc: kmap.keysyms_per_keycode as usize,
        keysyms: kmap.keysyms,
    };

    let win = conn.generate_id()?;
    let mask = EventMask::EXPOSURE
        | EventMask::STRUCTURE_NOTIFY
        | EventMask::BUTTON_PRESS
        | EventMask::BUTTON_RELEASE
        | EventMask::POINTER_MOTION
        | EventMask::KEY_PRESS
        | EventMask::KEY_RELEASE;

    conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        win,
        screen.root,
        0,
        0,
        w,
        h,
        0,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new().event_mask(mask),
    )?;

    let wm_protocols = conn.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
    let wm_delete = conn.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
    conn.change_property32(PropMode::REPLACE, win, wm_protocols, AtomEnum::ATOM, &[wm_delete])?;

    conn.map_window(win)?;
    conn.flush()?;

    let api = unsafe {
        egl::DynamicInstance::<egl::EGL1_4>::load_required_from_filename(format!("{prefix}/lib/libEGL.so"))?
    };
    let display = unsafe { api.get_display(egl::DEFAULT_DISPLAY) }.ok_or("No EGL display")?;
    api.initialize(display)?;
    api.bind_api(egl::OPENGL_ES_API)?;

    let mut configs = Vec::with_capacity(64);
    api.choose_config(
        display,
        &[egl::SURFACE_TYPE, egl::WINDOW_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES2_BIT, egl::NONE],
        &mut configs,
    )?;
    let config = configs
        .into_iter()
        .find(|c| api.get_config_attrib(display, *c, egl::NATIVE_VISUAL_ID).ok() == Some(screen.root_visual as egl::Int))
        .ok_or("No matching EGL config")?;

    let context = api.create_context(display, config, None, &[egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE])?;
    let surface = unsafe { api.create_window_surface(display, config, win as usize as egl::NativeWindowType, None)? };
    api.make_current(display, Some(surface), Some(surface), Some(context))?;
    api.swap_interval(display, 0)?;

    let gl = Arc::new(unsafe {
        glow::Context::from_loader_function(|name| api.get_proc_address(name).map_or(std::ptr::null(), |f| f as *const _))
    });
    let mut painter = egui_glow::Painter::new(gl.clone(), "", None, false)?;
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(scale);
    fonts::load_android_fonts(&ctx);

    let start = Instant::now();
    let mut event_queue = Vec::new();
    let mut next = Some(Instant::now());

    'main: loop {
        while let Some(ev) = conn.poll_for_event()? {
            if events::handle_x11_event(ev, wm_delete, &mut w, &mut h, scale, &keymap, &mut event_queue) {
                break 'main;
            }
            next = Some(Instant::now());
        }

        if next.is_some_and(|t| t <= Instant::now()) {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Default::default(), vec2(w as f32, h as f32) / scale)),
                time: Some(start.elapsed().as_secs_f64()),
                events: std::mem::take(&mut event_queue),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |root| draw_fn(root));
            next = out
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .and_then(|v| Instant::now().checked_add(v.repaint_delay));

            let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
            painter.clear([w.into(), h.into()], [0.0, 0.0, 0.0, 1.0]);
            painter.paint_and_update_textures([w.into(), h.into()], out.pixels_per_point, &prims, &mut out.textures_delta);
            out.textures_delta.clear();

            unsafe { gl.finish() };
            api.swap_buffers(display, surface)?;
        }
        sleep(Duration::from_millis(8));
    }
    Ok(())
}

