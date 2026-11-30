//! Shared chrome for the frameless windows: caption buttons and the drag area.
//!
//! GPUI hides the native title bar when `TitlebarOptions::appears_transparent`
//! is set, so on Windows each window has to draw its own minimize/maximize/close
//! buttons. They call the window APIs directly and stop event propagation, so a
//! click is handled exactly once.

use gpui::{Div, IntoElement, WindowControlArea, div, prelude::*, px, rgb};

pub(crate) const TITLE_BAR_BG: u32 = 0xf3_f4_f7;
pub(crate) const TITLE_BAR_BORDER: u32 = 0xd9_d9_d9;
pub(crate) const TITLE_TEXT: u32 = 0x3c_40_43;
pub(crate) const CONTROL_HOVER_BG: u32 = 0xe5_e7_eb;
pub(crate) const CONTROL_CLOSE_HOVER_BG: u32 = 0xc4_2b_1c;
pub(crate) const CONTROL_CLOSE_HOVER_TEXT: u32 = 0xff_ff_ff;

pub(crate) const TITLE_BAR_HEIGHT: f32 = 40.0;
const CONTROL_WIDTH: f32 = 46.0;
const CONTROL_HEIGHT: f32 = 32.0;

/// The minimize / maximize / close buttons for a frameless window.
///
/// Empty on macOS, where GPUI keeps the native traffic lights.
pub(crate) fn window_controls(close_only: bool) -> Div {
    let mut controls = div()
        .flex()
        .flex_none()
        .h_full()
        .items_center()
        .justify_end();

    if !cfg!(target_os = "windows") {
        return controls;
    }

    if !close_only {
        controls = controls
            .child(control_button("min", "─", WindowControlArea::Min, false))
            .child(control_button("max", "□", WindowControlArea::Max, false));
    }
    controls.child(control_button("close", "✕", WindowControlArea::Close, true))
}

fn control_button(
    id: &'static str,
    glyph: &'static str,
    area: WindowControlArea,
    is_close: bool,
) -> impl IntoElement {
    div()
        .id(id)
        .w(px(CONTROL_WIDTH))
        .h(px(CONTROL_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(TITLE_TEXT))
        .text_size(px(12.0))
        .window_control_area(area)
        .hover(move |button| {
            if is_close {
                button
                    .bg(rgb(CONTROL_CLOSE_HOVER_BG))
                    .text_color(rgb(CONTROL_CLOSE_HOVER_TEXT))
            } else {
                button.bg(rgb(CONTROL_HOVER_BG))
            }
        })
        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            // Handle the click here rather than letting the native hit test
            // run: GPUI's title bar is client area, so Windows never delivers
            // `WM_NCLBUTTONUP` for these buttons when the app consumes the
            // mouse down.
            match area {
                WindowControlArea::Min => window.minimize_window(),
                WindowControlArea::Max => crate::system::toggle_maximize(window),
                WindowControlArea::Close => window.remove_window(),
                WindowControlArea::Drag => window.start_window_move(),
            }
            cx.stop_propagation();
        })
        .child(glyph)
}
