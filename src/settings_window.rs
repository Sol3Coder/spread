//! The settings window: interface language and the Windows `.xlsx` association.

use gpui::{
    App, Bounds, Context, Div, FontWeight, MouseButton, Render, TitlebarOptions, Window,
    WindowBounds, WindowControlArea, WindowOptions, div, point, prelude::*, px, rgb,
};

use crate::{
    i18n::{Lang, Strings},
    settings::{self, SettingsHandle},
    system,
    ui::{self, TITLE_BAR_BG, TITLE_BAR_BORDER, TITLE_BAR_HEIGHT, TITLE_TEXT},
};

const PAGE_BG: u32 = 0xff_ff_ff;
const MUTED_TEXT: u32 = 0x5f_63_68;
const ACCENT: u32 = 0x1a_73_e8;
const ACCENT_HOVER: u32 = 0x18_64_c9;
const ROW_HOVER_BG: u32 = 0xf1_f3_f5;
const TOGGLE_OFF: u32 = 0xbc_c0_c6;
const SUCCESS_TEXT: u32 = 0x1e_7b_34;
const ERROR_TEXT: u32 = 0xb3_26_1e;

pub(crate) struct SettingsWindow {
    settings: SettingsHandle,
    association_error: Option<String>,
}

/// Opens the settings window, focusing it if it is already open.
pub(crate) fn open(cx: &mut App) -> anyhow::Result<()> {
    if let Some(existing) = cx
        .windows()
        .into_iter()
        .find(|window| window.downcast::<SettingsWindow>().is_some())
    {
        let _ = existing.update(cx, |_, window, _| window.activate_window());
        return Ok(());
    }

    let bounds = settings_bounds(cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(gpui::size(px(460.0), px(480.0))),
            is_resizable: true,
            is_minimizable: true,
            titlebar: Some(TitlebarOptions {
                title: Some(
                    format!("spread - {}", settings::global().strings().settings_title).into(),
                ),
                appears_transparent: true,
                traffic_light_position: Some(point(px(16.0), px(13.0))),
            }),
            ..Default::default()
        },
        |window, cx| cx.new(|cx| SettingsWindow::new(settings::global(), window, cx)),
    )
    .map_err(|error| anyhow::anyhow!("failed to open the settings window: {error}"))?;

    cx.activate(true);
    Ok(())
}

/// Center the window in the primary display, shrinking it to fit small or
/// heavily scaled screens.
fn settings_bounds(cx: &App) -> Bounds<gpui::Pixels> {
    const WIDTH: f32 = 560.0;
    // Tall enough for the language, preview-notice and Windows-integration
    // sections plus the close button, even at 100% scaling.
    const HEIGHT: f32 = 720.0;

    let Some(display) = cx.primary_display() else {
        return Bounds::centered(None, gpui::size(px(WIDTH), px(HEIGHT)), cx);
    };
    let available = display.bounds();
    let size = gpui::size(
        px(WIDTH).min(available.size.width * 0.9),
        px(HEIGHT).min(available.size.height * 0.9),
    );
    Bounds::centered(Some(display.id()), size, cx)
}

impl SettingsWindow {
    pub(crate) fn new(
        settings: SettingsHandle,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Self {
        Self {
            settings,
            association_error: None,
        }
    }

    fn choose_language(&mut self, preference: Option<Lang>, cx: &mut Context<'_, Self>) {
        if let Err(error) = self.settings.set_language(preference) {
            eprintln!("failed to save settings: {error:#}");
        }
        // Languages are read during render, so every open window has to redraw.
        cx.refresh_windows();
    }

    fn toggle_preview_notice(&mut self, cx: &mut Context<'_, Self>) {
        let enabled = !self.settings.preview_notice();
        if let Err(error) = self.settings.set_preview_notice(enabled) {
            eprintln!("failed to save settings: {error:#}");
        }
        // Document windows read the flag on open, but redraw so a reopened one
        // never shows a stale banner.
        cx.refresh_windows();
    }

    fn toggle_association(&mut self, cx: &mut Context<'_, Self>) {
        let currently_registered = system::xlsx_association_registered();
        self.association_error = match system::set_xlsx_association(!currently_registered) {
            Ok(()) => None,
            Err(error) => {
                eprintln!("failed to update the .xlsx association: {error:#}");
                Some(format!("{error:#}"))
            }
        };
        cx.notify();
    }

    fn open_default_apps() {
        if let Err(error) = system::open_default_apps_settings() {
            eprintln!("failed to open the default apps settings: {error:#}");
        }
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let lang = self.settings.language();
        let strings = lang.strings();
        let preference = self.settings.language_preference();
        let associated = system::xlsx_association_registered();

        div()
            .id("settings-window")
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(PAGE_BG))
            .text_color(rgb(TITLE_TEXT))
            .text_size(px(13.0))
            .font_family(lang.ui_font_family())
            .child(settings_title_bar(strings))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p(px(24.0))
                    .overflow_hidden()
                    .child(section_title(strings.settings_language))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(language_option(
                                strings.settings_language_system,
                                preference.is_none(),
                                cx.listener(|view: &mut Self, _, _, cx| {
                                    view.choose_language(None, cx);
                                }),
                            ))
                            .children(Lang::ALL.into_iter().map(|lang| {
                                let selected = preference == Some(lang);
                                language_option(
                                    lang.label(),
                                    selected,
                                    cx.listener(move |view: &mut Self, _, _, cx| {
                                        view.choose_language(Some(lang), cx);
                                    }),
                                )
                            })),
                    )
                    .child(muted(strings.settings_language_hint))
                    .child(divider())
                    .child(section_title(strings.settings_preview_section))
                    .child(
                        div()
                            .id("preview-notice-toggle")
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .p(px(12.0))
                            .rounded_md()
                            .cursor_pointer()
                            .hover(|row| row.bg(rgb(ROW_HOVER_BG)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|view: &mut Self, _, _, cx| {
                                    view.toggle_preview_notice(cx);
                                }),
                            )
                            .child(strings.settings_preview_notice)
                            .child(toggle(self.settings.preview_notice())),
                    )
                    .child(muted(strings.settings_preview_notice_hint))
                    .child(divider())
                    .child(section_title(strings.settings_windows))
                    .child(self.windows_section(strings, associated, cx))
                    .child(divider())
                    .child(
                        div().flex().justify_end().child(
                            div()
                                .id("settings-close")
                                .px(px(14.0))
                                .h(px(30.0))
                                .flex()
                                .items_center()
                                .rounded_md()
                                .border_1()
                                .border_color(rgb(TITLE_BAR_BORDER))
                                .cursor_pointer()
                                .hover(|button| button.bg(rgb(ROW_HOVER_BG)))
                                .on_mouse_down(MouseButton::Left, |_, window, _| {
                                    window.remove_window();
                                })
                                .child(strings.settings_close),
                        ),
                    ),
            )
    }
}

impl SettingsWindow {
    fn windows_section(
        &self,
        strings: &'static Strings,
        associated: bool,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        if !system::FILE_ASSOCIATIONS_SUPPORTED {
            return div().child(muted(strings.settings_association_unsupported));
        }

        let status = if let Some(error) = self.association_error.as_ref() {
            let hint = if error.contains("0x80070005") || error.contains("拒绝访问") {
                strings.settings_association_denied
            } else {
                strings.settings_associate_hint
            };
            div()
                .flex()
                .flex_col()
                .gap_1()
                .text_color(rgb(ERROR_TEXT))
                .child(format!("{}: {error}", strings.settings_association_failed))
                .child(muted(hint))
        } else if associated {
            div()
                .text_color(rgb(SUCCESS_TEXT))
                .child(strings.settings_association_on)
        } else {
            div()
                .text_color(rgb(MUTED_TEXT))
                .child(strings.settings_association_off)
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .id("xlsx-association")
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .p(px(12.0))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|row| row.bg(rgb(ROW_HOVER_BG)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|view: &mut Self, _, _, cx| {
                            view.toggle_association(cx);
                        }),
                    )
                    .child(strings.settings_associate_xlsx)
                    .child(toggle(associated)),
            )
            .child(status)
            .child(muted(strings.settings_associate_hint))
            .child(muted(strings.settings_restart_explorer_hint))
            .child(
                div().flex().child(
                    div()
                        .id("open-default-apps")
                        .px(px(14.0))
                        .h(px(30.0))
                        .flex()
                        .items_center()
                        .rounded_md()
                        .bg(rgb(ACCENT))
                        .text_color(rgb(0xff_ff_ff))
                        .cursor_pointer()
                        .hover(|button| button.bg(rgb(ACCENT_HOVER)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_: &mut Self, _, _, _| Self::open_default_apps()),
                        )
                        .child(strings.settings_open_default_apps),
                ),
            )
    }
}

fn settings_title_bar(strings: &'static Strings) -> Div {
    div()
        .h(px(TITLE_BAR_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .pl(px(16.0))
        .bg(rgb(TITLE_BAR_BG))
        .border_b_1()
        .border_color(rgb(TITLE_BAR_BORDER))
        .child(
            div()
                .id("settings-title-drag")
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .font_weight(FontWeight::BOLD)
                .window_control_area(WindowControlArea::Drag)
                .on_mouse_down(MouseButton::Left, |_, window, _| {
                    window.start_window_move();
                })
                .child(strings.settings_title),
        )
        .child(ui::window_controls(true))
}

fn section_title(text: &'static str) -> Div {
    div()
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

fn muted(text: &'static str) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(rgb(MUTED_TEXT))
        .child(text)
}

fn divider() -> Div {
    div().h(px(1.0)).w_full().bg(rgb(TITLE_BAR_BORDER))
}

fn language_option(
    label: &'static str,
    selected: bool,
    on_click: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(label)
        .px(px(14.0))
        .h(px(30.0))
        .flex()
        .items_center()
        .rounded_md()
        .border_1()
        .border_color(rgb(if selected { ACCENT } else { TITLE_BAR_BORDER }))
        .when(selected, |button| {
            button
                .bg(rgb(0xe8_f0_fe))
                .text_color(rgb(ACCENT))
                .font_weight(FontWeight::SEMIBOLD)
        })
        .cursor_pointer()
        .hover(|button| button.bg(rgb(ROW_HOVER_BG)))
        .on_mouse_down(MouseButton::Left, on_click)
        .child(label)
}

fn toggle(checked: bool) -> Div {
    div()
        .w(px(36.0))
        .h(px(20.0))
        .flex_none()
        .rounded_full()
        .px(px(2.0))
        .flex()
        .items_center()
        .bg(rgb(if checked { ACCENT } else { TOGGLE_OFF }))
        .when(checked, gpui::Styled::justify_end)
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded_full()
                .bg(rgb(0xff_ff_ff)),
        )
}
