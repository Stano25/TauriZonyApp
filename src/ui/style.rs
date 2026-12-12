use gpui_kit::{
    component::{Theme, ThemeMode},
    *,
};

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub main: Rgba,
    pub sidebar: Rgba,
    pub card: Rgba,
    pub panel: Rgba,
    pub text: Rgba,
    pub label: Rgba,
    pub border: Rgba,
    pub edge: Rgba,
    pub stroke: Rgba,
    pub accent: Rgba,
    pub hover: Rgba,
    pub soft: Rgba,
    pub nav_hover: Rgba,
    pub danger: Rgba,
    pub success: Rgba,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let c = |light, night| rgb(if dark { night } else { light });
        Self {
            main: c(0xf7f8fa, 0x212227),
            sidebar: c(0xeceef1, 0x242529),
            card: c(0xffffff, 0x26272d),
            panel: c(0xf7f8fa, 0x26272d),
            text: c(0x17181c, 0xf4f4f6),
            label: c(0x4a4d57, 0xc6c6cd),
            border: c(0xd3d6dd, 0x3a3b44),
            edge: c(0xe3e6ec, 0x3a3b44),
            stroke: c(0xc9cdd6, 0x43444e),
            accent: c(0x0a66d0, 0x4c8dff),
            hover: c(0x0850a3, 0x3a7bf0),
            nav_hover: c(0xeceef2, 0x33343c),
            soft: rgba(if dark { 0x4c8dff24 } else { 0x0a66d01a }),
            danger: c(0xd13438, 0xe5484d),
            success: c(0x2f9e44, 0x46a758),
        }
    }

    pub fn apply(dark: bool, cx: &mut App) -> Self {
        let p = Self::new(dark);
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            None,
            cx,
        );
        Theme::update(cx, |t| {
            t.radius = px(8.);
            t.colors.background = p.card.into();
            t.colors.popover = p.card.into();
            t.colors.popover_foreground = p.text.into();
            t.colors.foreground = p.label.into();
            t.colors.primary = p.accent.into();
            t.colors.input = p.stroke.into();
            t.colors.border = p.border.into();
            t.colors.ring = p.accent.into();
            #[cfg(windows)]
            {
                t.font_family = "Arial".into();
            }
        });
        p
    }

    pub fn card(self, heading: &'static str) -> Div {
        col()
            .flex_none()
            .w_full()
            .gap(px(14.))
            .px(px(20.))
            .py(px(18.))
            .rounded(px(12.))
            .border_1()
            .border_color(self.edge)
            .bg(self.card)
            .shadow_sm()
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(self.label)
                    .child(heading.to_uppercase()),
            )
    }

    pub fn field(self, label: impl Into<SharedString>) -> Div {
        col().w_full().max_w(px(640.)).min_w_0().gap(px(6.)).child(
            div()
                .text_color(self.label)
                .text_size(px(13.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(label.into()),
        )
    }

    pub fn button(self, id: impl Into<ElementId>, title: &'static str) -> Stateful<Div> {
        row()
            .id(id)
            .flex_none()
            .justify_center()
            .h(px(36.))
            .px(px(16.))
            .bg(self.accent)
            .text_color(rgb(0xffffff))
            .rounded(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |el| el.bg(self.hover))
            .child(title)
    }
}

pub(super) fn row() -> Div {
    div().flex().flex_row().items_center()
}
pub(super) fn col() -> Div {
    div().flex().flex_col()
}

pub(super) fn icon(data: &'static [u8], color: Rgba) -> impl IntoElement {
    svg().data(data).size(px(18.)).text_color(color)
}
