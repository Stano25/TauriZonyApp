use super::*;
use std::time::Duration;
use Page::*;

const SECTIONS: [(&str, [(&str, Page); 3]); 3] = [
    (
        "Zóny",
        [("GSM", GsmZones), ("LTE", LteZones), ("5G", FiveZones)],
    ),
    (
        "Body",
        [
            ("LTE", LtePoints),
            ("5G", FivePoints),
            ("NSA 5G", NsaPoints),
        ],
    ),
    (
        "Protokoly",
        [("LTE", LteReport), ("5G", FiveReport), ("DB", DbReport)],
    ),
];

impl Zony {
    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let mut menu = col().gap(px(8.)).px(px(14.)).py(px(18.)).child(
            row()
                .justify_center()
                .text_size(px(17.))
                .line_height(px(21.))
                .mb(px(18.))
                .font_weight(FontWeight::BOLD)
                .child("Zóny App"),
        );
        for (i, (name, tabs)) in SECTIONS.into_iter().enumerate() {
            let open = self.menu == Some(i);
            let active = tabs.iter().any(|(_, page)| *page == self.page);
            let color = if active { p.accent } else { p.label };
            let arrow: &[u8] = if open {
                include_bytes!("../assets/icons/chevron-down.svg")
            } else {
                include_bytes!("../assets/icons/chevron-forward.svg")
            };
            let mut section = col().child(
                row()
                    .id(("section", i))
                    .justify_between()
                    .px(px(14.))
                    .h(px(40.))
                    .rounded(px(10.))
                    .text_size(px(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color)
                    .when(active, |el| el.bg(p.soft))
                    .when(!active, |el| el.hover(move |el| el.bg(p.nav_hover)))
                    .cursor_pointer()
                    .child(name)
                    .child(icon(arrow, color))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.menu = (!open).then_some(i);
                        cx.notify();
                    })),
            );
            if open {
                let mut list = col()
                    .ml(px(6.))
                    .pl(px(8.))
                    .gap(px(4.))
                    .border_l_2()
                    .border_color(p.border);
                for (title, page) in tabs {
                    list = list.child(
                        row()
                            .id(("tab", page as usize))
                            .h(px(31.))
                            .flex_none()
                            .px(px(12.))
                            .rounded(px(8.))
                            .text_color(p.label)
                            .cursor_pointer()
                            .hover(move |el| el.bg(p.nav_hover))
                            .when(page == self.page, |el| {
                                el.bg(p.soft)
                                    .text_color(p.accent)
                                    .font_weight(FontWeight::SEMIBOLD)
                            })
                            .child(title)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.navigate(page, window, cx)
                            })),
                    );
                }
                section = section.child(
                    div()
                        .overflow_hidden()
                        .mt(px(4.))
                        .child(list)
                        .with_animation(
                            ("expand", i),
                            Animation::new(Duration::from_millis(220)),
                            |el, t| el.h(px(101. * (1. - (1. - t).powi(3)))),
                        ),
                );
            }
            menu = menu.child(section);
        }
        col()
            .w(px(225.))
            .flex_none()
            .h_full()
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.border)
            .child(
                div()
                    .id("navigation")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(menu),
            )
            .child(
                row()
                    .id("settings")
                    .flex_none()
                    .h(px(45.))
                    .justify_center()
                    .border_t_1()
                    .border_color(p.border)
                    .text_color(if self.page == Settings {
                        p.accent
                    } else {
                        p.label
                    })
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .hover(|el| el.bg(rgba(0x8080801a)))
                    .child("Nastavenia")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.navigate(Settings, window, cx)),
                    ),
            )
    }

    fn terminal(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = self.colors;
        let open = self.settings.is_terminal_open;
        let available = window.viewport_size().height;
        let height = if open {
            self.terminal_height
                .unwrap_or(available * 0.3)
                .min(available * 0.4)
        } else {
            px(28.)
        };
        let glyph: &[u8] = if open {
            include_bytes!("../assets/icons/close.svg")
        } else {
            include_bytes!("../assets/icons/chevron-up.svg")
        };
        let header = row()
            .h(px(28.))
            .flex_none()
            .bg(p.panel)
            .border_b_1()
            .border_color(p.border)
            .justify_between()
            .px(px(16.))
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .child(row().gap(px(8.)).child("TERMINAL").when(
                show_error_badge(open, &self.logs),
                |label| {
                    label.child(
                        row()
                            .id("terminal-error")
                            .size(px(17.))
                            .rounded(px(5.))
                            .justify_center()
                            .bg(p.danger)
                            .text_color(rgb(0xffffff))
                            .text_size(px(13.))
                            .line_height(px(17.))
                            .child("!")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_terminal(cx))),
                    )
                },
            ))
            .child(
                row()
                    .id("terminal-toggle")
                    .size(px(23.))
                    .justify_center()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(move |el| el.bg(p.border))
                    .child(icon(glyph, p.label))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_terminal(cx))),
            );
        let mut panel = col()
            .relative()
            .flex_none()
            .h(height)
            .bg(p.card)
            .border_t_1()
            .border_color(p.border)
            .child(header);
        if open {
            let messages = self.logs.iter().map(|(level, msg)| {
                let color = match level {
                    Level::Normal => p.text,
                    Level::Success => p.success,
                    Level::Error => p.danger,
                };
                div().mb(px(4.)).text_color(color).child(msg.clone())
            });
            panel = panel
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(
                            div()
                                .id("logs")
                                .size_full()
                                .overflow_y_scroll()
                                .track_scroll(&self.log_scroll)
                                .px(px(16.))
                                .py(px(10.))
                                .font_family(Theme::global(cx).mono_font_family.clone())
                                .text_size(px(13.))
                                .line_height(px(19.))
                                .children(messages),
                        )
                        .vertical_scrollbar(&self.log_scroll),
                )
                .child(
                    div()
                        .id("resize")
                        .absolute()
                        .top(px(-2.))
                        .left_0()
                        .w_full()
                        .h(px(5.))
                        .cursor(CursorStyle::ResizeUpDown)
                        .hover(move |el| el.bg(p.accent))
                        .when(self.resizing, |el| el.bg(p.accent))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.resizing = true;
                                cx.notify();
                            }),
                        ),
                );
        }
        panel
    }

    fn toggle_terminal(&mut self, cx: &mut Context<Self>) {
        self.settings.is_terminal_open = !self.settings.is_terminal_open;
        self.terminal_height = None;
        self.log_scroll.scroll_to_bottom();
        self.persist(cx);
    }
}

use gpui_kit::component::Theme;

impl Render for Zony {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.colors;
        let header = div()
            .text_size(px(22.))
            .line_height(px(27.))
            .font_weight(FontWeight::BOLD)
            .pb(px(16.))
            .border_b_1()
            .border_color(p.border)
            .child(self.page.title());
        let content = div()
            .relative()
            .flex_1()
            .min_h_0()
            .bg(p.main)
            .child(
                div()
                    .id("content")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.content_scroll)
                    .child(
                        col()
                            .px(px(28.))
                            .py(px(24.))
                            .gap(px(20.))
                            .child(header)
                            .child(self.form(cx)),
                    ),
            )
            .vertical_scrollbar(&self.content_scroll);
        row()
            .size_full()
            .text_size(px(14.))
            .text_color(p.text)
            .child(self.sidebar(cx))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(content)
                    .child(self.terminal(window, cx)),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if !this.resizing {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    this.resizing = false;
                    cx.notify();
                    return;
                }
                let h = window.viewport_size().height;
                let proposed = h - event.position.y;
                if proposed < px(38.) {
                    this.resizing = false;
                    this.settings.is_terminal_open = false;
                    this.persist(cx);
                } else {
                    this.terminal_height = Some(proposed.min(h * 0.4));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.resizing {
                        this.resizing = false;
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.resizing {
                        this.resizing = false;
                        cx.notify();
                    }
                }),
            )
    }
}
