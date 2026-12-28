use super::widgets::{choice, choice_value, element_tile, page_header, TileDetail};
use chelete_lib::prefs::TEXT_SCALES;
use gpui_kit::{div, prelude::*, rems, App, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString, Subscription, Window};
use super::kit::{
    font_choice, fonts, panel, searchable_select, select, separator, ActivePalette as _, Appearance, ChoiceState,
    ChoiceStateExt as _, Corners, FontChoiceState, ThemeStyle,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn row(label: &str, description: Option<&str>, value: impl IntoElement, cx: &App) -> Div {
    let t = cx.palette();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(rems(1.))
        .child(
            // Long descriptions wrap rather than push the control out of the card.
            div()
                .flex_1()
                .min_w_0()
                .child(label.to_string())
                .children(description.map(|d| div().text_color(t.secondary).child(d.to_string()))),
        )
        .child(div().flex_shrink_0().text_color(t.secondary).child(value))
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsEvent {
    TextScale(u16),
    Corners(Corners),
    Style(ThemeStyle),
    /// None goes back to the style's font.
    Font(Option<SharedString>),
    MonoFont(Option<SharedString>),
}

pub struct SettingsScreen {
    scale: Entity<ChoiceState>,
    /// The size the dropdown currently shows, so showing a size chosen
    /// elsewhere (the keyboard) is not mistaken for a new choice.
    shown: u16,
    corners: Entity<ChoiceState>,
    style: Entity<ChoiceState>,
    font: Entity<FontChoiceState>,
    mono_font: Entity<FontChoiceState>,
    _subs: Vec<Subscription>,
}

/// The value standing for "the style's own font" in the font pickers.
const STYLE_FONT: &str = "";

fn font_items(families: &[String]) -> Vec<(String, String)> {
    std::iter::once((STYLE_FONT.to_string(), "Style default".to_string()))
        .chain(families.iter().map(|f| (f.clone(), f.clone())))
        .collect()
}

fn font_from_value(value: &str) -> Option<SharedString> {
    (value != STYLE_FONT).then(|| SharedString::from(value.to_string()))
}

impl EventEmitter<SettingsEvent> for SettingsScreen {}

fn scale_items() -> Vec<(String, String)> {
    TEXT_SCALES.iter().map(|s| (s.to_string(), format!("{s}%"))).collect()
}

impl SettingsScreen {
    pub fn new(
        text_scale: u16,
        corners: Corners,
        appearance: &Appearance,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let style_items = ThemeStyle::ALL.iter().map(|s| (s.key().to_string(), s.label().to_string())).collect();
        let style = choice(style_items, Some(appearance.style.key()), window, cx);
        let mut shown_style = appearance.style;
        let style_sub = cx.observe(&style, move |_, state, cx| {
            if let Some(chosen) = choice_value(&state, cx).map(|v| ThemeStyle::from_key(&v)) {
                if chosen != shown_style {
                    shown_style = chosen;
                    cx.emit(SettingsEvent::Style(chosen));
                }
            }
        });

        let families = fonts::families(cx);
        let mut font_subs = Vec::new();
        let mut font_picker = |current: &Option<SharedString>, event: fn(Option<SharedString>) -> SettingsEvent,
                               window: &mut Window, cx: &mut Context<Self>| {
            let state = font_choice(font_items(&families), current.as_deref().unwrap_or(STYLE_FONT), window, cx);
            let mut shown = current.clone();
            font_subs.push(cx.observe(&state, move |_, state, cx| {
                if let Some(chosen) = state.read(cx).selected_value().map(|v| font_from_value(v)) {
                    if chosen != shown {
                        shown = chosen.clone();
                        cx.emit(event(chosen));
                    }
                }
            }));
            state
        };
        let font = font_picker(&appearance.font, SettingsEvent::Font, window, cx);
        let mono_font = font_picker(&appearance.mono_font, SettingsEvent::MonoFont, window, cx);

        let scale = choice(scale_items(), Some(&text_scale.to_string()), window, cx);
        let corner_items = Corners::ALL.iter().map(|c| (c.key().to_string(), c.label().to_string())).collect();
        let corners_choice = choice(corner_items, Some(corners.key()), window, cx);
        let mut shown_corners = corners;
        let corners_sub = cx.observe(&corners_choice, move |_, state, cx| {
            if let Some(chosen) = choice_value(&state, cx).map(|v| Corners::from_key(&v)) {
                if chosen != shown_corners {
                    shown_corners = chosen;
                    cx.emit(SettingsEvent::Corners(chosen));
                }
            }
        });
        let sub = cx.observe(&scale, |this, state, cx| {
            if let Some(percent) = choice_value(&state, cx).and_then(|v| v.parse::<u16>().ok()) {
                if percent != this.shown {
                    this.shown = percent;
                    cx.emit(SettingsEvent::TextScale(percent));
                }
            }
        });
        let mut subs = vec![sub, corners_sub, style_sub];
        subs.extend(font_subs);
        Self { scale, shown: text_scale, corners: corners_choice, style, font, mono_font, _subs: subs }
    }

    /// Reflect a size that was changed elsewhere (a keyboard shortcut).
    pub fn show_scale(&mut self, percent: u16, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown == percent {
            return;
        }
        self.shown = percent;
        let index = TEXT_SCALES.iter().position(|s| *s == percent);
        self.scale.update(cx, |state, cx| state.set_selected(index, window, cx));
        cx.notify();
    }

    #[cfg(test)]
    pub fn shown(&self) -> u16 {
        self.shown
    }

    #[cfg(test)]
    pub fn choose_corners(&mut self, corners: Corners, window: &mut Window, cx: &mut Context<Self>) {
        let index = Corners::ALL.iter().position(|c| *c == corners);
        self.corners.update(cx, |state, cx| state.set_selected(index, window, cx));
    }

    #[cfg(test)]
    pub fn choose_style(&mut self, style: ThemeStyle, window: &mut Window, cx: &mut Context<Self>) {
        let index = ThemeStyle::ALL.iter().position(|s| *s == style);
        self.style.update(cx, |state, cx| state.set_selected(index, window, cx));
    }

    #[cfg(test)]
    pub fn choose(&mut self, percent: u16, window: &mut Window, cx: &mut Context<Self>) {
        let index = TEXT_SCALES.iter().position(|s| *s == percent);
        self.scale.update(cx, |state, cx| state.set_selected(index, window, cx));
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = Page {
            scale: &self.scale,
            corners: &self.corners,
            style: &self.style,
            font: &self.font,
            mono_font: &self.mono_font,
        };
        render_page(page, window, cx)
    }
}

/// `path` with the home folder written as `~`.
fn home_relative(path: &std::path::Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(|p| p.to_path_buf())) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

struct Page<'a> {
    scale: &'a Entity<ChoiceState>,
    corners: &'a Entity<ChoiceState>,
    style: &'a Entity<ChoiceState>,
    font: &'a Entity<FontChoiceState>,
    mono_font: &'a Entity<FontChoiceState>,
}

fn render_page(page: Page, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let t = cx.palette().clone();
    let style = Appearance::current(cx).style;
    let font_hint = format!("Add .ttf or .otf files to {}", home_relative(&fonts::user_font_dir()));

    let appearance = panel("Appearance", cx)
        .child(row("Style", Some(style.description()), div().w(rems(12.)).child(select("theme-style", page.style, window, cx)), cx))
        .child(separator(cx))
        .child(row("Font", Some(font_hint.as_str()), div().w(rems(12.)).child(searchable_select("font", page.font, window, cx)), cx))
        .child(separator(cx))
        .child(row("Monospace font", Some("Shortcuts and figures in code style"), div().w(rems(12.)).child(searchable_select("mono-font", page.mono_font, window, cx)), cx))
        .child(separator(cx))
        .child(row("Text size", Some("Ctrl + larger, Ctrl - smaller, Ctrl 0 reset"), div().w(rems(7.)).child(select("text-scale", page.scale, window, cx)), cx))
        .child(separator(cx))
        .child(row("Corners", Some("Style default keeps the style's own corners"), div().w(rems(9.)).child(select("corners", page.corners, window, cx)), cx));

    let finance = panel("Finance", cx)
        .child(row("Base Currency", None, "USD", cx))
        .child(separator(cx))
        .child(row("Month Start", None, "1st", cx));

    let about = panel("About", cx)
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.75))
                .child(element_tile(4.5, TileDetail::Full, cx))
                .child(
                    div()
                        .child(div().text_size(rems(1.)).font_weight(gpui_kit::FontWeight::BOLD).child("Chelete"))
                        .child(div().text_color(t.secondary).child(format!("Version {VERSION}"))),
                ),
        )
        .child(div().text_color(t.secondary).child(
            "A fast, keyboard-driven personal finance tracker for Linux. Manage accounts, \
             track transactions, and project your balance over time — without touching the \
             mouse. Comes in a range of styles, from Swiss to Neubrutalism.",
        ))
        .child(separator(cx))
        .child(row("Author", None, "Victor Phos", cx))
        .child(separator(cx))
        .child(row("License", None, "MIT", cx));

    div()
        .id("settings")
        .size_full()
        .overflow_y_scroll()
        .px(rems(2.)).py(rems(1.75))
        .flex()
        .flex_col()
        .gap(rems(1.))
        .child(page_header("Settings", div(), cx))
        .child(div().max_w(rems(36.)).flex().flex_col().gap(rems(1.)).child(appearance).child(finance).child(about))
}
