//! The app's colours, fonts, corners, borders and shadows, and their
//! projection onto gpui-component's theme (which also feeds gpui-base's
//! primitives). Each theme style (see `styles`) produces one.
use gpui_kit::component::{Theme as ComponentTheme, ThemeMode};
use gpui_kit::{
    black, point, px, App, BoxShadow, Global, Hsla, Pixels, SharedString, WindowBackgroundAppearance,
};

/// How raised surfaces are set off from the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Elevation {
    /// Flat: borders only.
    Flat,
    /// A soft, blurred drop shadow.
    Soft,
    /// A solid, unblurred shadow offset down and right by this many pixels,
    /// in the card border colour (neubrutalism).
    Hard(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub name: SharedString,
    pub dark: bool,
    /// The window background. See-through when the desktop frosts windows.
    pub background: Hsla,
    /// Always-opaque background for things layered over the page: dialogs,
    /// the command palette, scrims.
    pub solid: Hsla,
    /// Raised areas: the sidebar, cards, toasts.
    pub surface: Hsla,
    pub foreground: Hsla,
    /// De-emphasised text: labels, hints, captions.
    pub secondary: Hsla,
    /// Text that must stand out on `surface`.
    pub bright: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub selection: Hsla,
    pub border: Hsla,
    pub danger: Hsla,
    pub warning: Hsla,
    pub success: Hsla,
    /// Data-series colours in order of use, starting with the accent.
    pub chart: [Hsla; 5],
    pub font: SharedString,
    pub mono_font: SharedString,
    /// Corner radius the source theme uses for controls and for large surfaces.
    pub radius: Pixels,
    pub radius_lg: Pixels,
    /// Border width of cards, tables, dialogs and outlined controls.
    pub border_width: Pixels,
    /// Border colour of cards, tables and dialogs.
    pub card_border: Hsla,
    pub elevation: Elevation,
    /// See-through and blurred for glass styles, opaque otherwise.
    pub window_background: WindowBackgroundAppearance,
}
impl Global for Palette {}

/// How rounded corners are, chosen in Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corners {
    /// Whatever the theme style uses.
    #[default]
    System,
    Square,
    Rounded,
}
impl Global for Corners {}

impl Corners {
    pub const ALL: [Corners; 3] = [Corners::System, Corners::Square, Corners::Rounded];

    pub fn key(self) -> &'static str {
        match self {
            Corners::System => "system",
            Corners::Square => "square",
            Corners::Rounded => "rounded",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Corners::System => "Style default",
            Corners::Square => "Square",
            Corners::Rounded => "Rounded",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL.into_iter().find(|c| c.key() == key).unwrap_or_default()
    }
}

pub trait ActivePalette {
    fn palette(&self) -> &Palette;
}
impl ActivePalette for App {
    fn palette(&self) -> &Palette {
        self.global::<Palette>()
    }
}

impl Palette {
    /// Selected rows and items.
    /// Solid over an opaque page, so hard shadows beneath cannot show through.
    pub fn selected_fill(&self) -> Hsla {
        if self.background.a < 1. {
            self.foreground.opacity(0.12)
        } else {
            mix(self.background, self.foreground, 0.12)
        }
    }

    /// Hairlines: card and table borders, rules between rows.
    pub fn divider(&self) -> Hsla {
        self.foreground.opacity(0.1)
    }

    /// The colour of card edges: the style's border when it is bold, a
    /// faint hairline otherwise.
    pub fn card_edge(&self) -> Hsla {
        if self.bold_borders() { self.card_border } else { self.divider() }
    }

    /// Whether borders are drawn heavier than a hairline.
    pub fn bold_borders(&self) -> bool {
        self.border_width > px(1.)
    }

    /// The shadow under cards and tables.
    pub fn card_shadow(&self) -> Vec<BoxShadow> {
        match self.elevation {
            Elevation::Flat => Vec::new(),
            Elevation::Soft => vec![shadow(black().opacity(if self.dark { 0.35 } else { 0.08 }), 0., 2., 8.)],
            Elevation::Hard(offset) => vec![shadow(self.card_border, offset, offset, 0.)],
        }
    }

    /// The shadow under buttons, smaller than a card's.
    pub fn control_shadow(&self) -> Vec<BoxShadow> {
        match self.elevation {
            Elevation::Hard(offset) => vec![shadow(self.card_border, offset * 0.6, offset * 0.6, 0.)],
            _ => Vec::new(),
        }
    }

    /// The shadow under dialogs: every style lifts dialogs off the page.
    pub fn dialog_shadow(&self) -> Vec<BoxShadow> {
        match self.elevation {
            Elevation::Hard(offset) => vec![shadow(self.card_border, offset + 2., offset + 2., 0.)],
            _ => vec![shadow(black().opacity(0.24), 0., 8., 24.)],
        }
    }

    /// Radius after the Corners setting.
    pub fn corner_radius(&self, cx: &App) -> (Pixels, Pixels) {
        match cx.try_global::<Corners>().copied().unwrap_or_default() {
            Corners::System => (self.radius, self.radius_lg),
            Corners::Square => (px(0.), px(0.)),
            Corners::Rounded => (px(6.), px(10.)),
        }
    }

    /// gpui-component's built-in theme for the system light/dark appearance.
    pub fn component_default(cx: &mut App) -> Self {
        ComponentTheme::change(cx.window_appearance(), None, cx);
        let t = ComponentTheme::global(cx);
        Self {
            name: if t.mode.is_dark() { "Default Dark" } else { "Default Light" }.into(),
            dark: t.mode.is_dark(),
            background: t.background,
            solid: t.background,
            surface: t.secondary,
            foreground: t.foreground,
            secondary: t.muted_foreground,
            bright: t.foreground,
            accent: t.primary,
            on_accent: t.primary_foreground,
            selection: t.selection,
            border: t.border,
            danger: t.danger,
            warning: t.warning,
            success: t.success,
            chart: [t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5],
            font: t.font_family.clone(),
            mono_font: t.mono_font_family.clone(),
            radius: t.radius,
            radius_lg: t.radius_lg,
            border_width: px(1.),
            card_border: t.border,
            elevation: Elevation::Flat,
            window_background: WindowBackgroundAppearance::Opaque,
        }
    }

    /// Make this the app palette and restyle every gpui-component control with it.
    pub fn apply(self, cx: &mut App) {
        let mode = if self.dark { ThemeMode::Dark } else { ThemeMode::Light };
        // Keep the text size chosen in Settings: loading a theme resets it.
        let font_size = ComponentTheme::global(cx).font_size;
        ComponentTheme::change(mode, None, cx);
        let (radius, radius_lg) = self.corner_radius(cx);
        let p = self.clone();
        ComponentTheme::update(cx, move |t| {
            t.font_size = font_size;
            t.font_family = p.font.clone();
            t.mono_font_family = p.mono_font.clone();
            t.radius = radius;
            t.radius_lg = radius_lg;
            // Soft styles let controls cast gpui-component's own small shadow;
            // hard-shadow styles draw theirs in the kit wrappers instead.
            t.shadow = p.elevation == Elevation::Soft;

            let hover = p.foreground.opacity(0.08);
            let active = p.foreground.opacity(0.16);
            t.background = p.background;
            t.foreground = p.foreground;
            t.border = p.border;
            t.input = p.border;
            t.ring = p.accent;
            t.caret = p.foreground;
            t.selection = p.selection;
            t.link = p.accent;
            t.link_hover = p.accent;
            t.link_active = p.accent;

            t.primary = p.accent;
            t.primary_hover = p.accent.opacity(0.9);
            t.primary_active = p.accent.opacity(0.8);
            t.primary_foreground = p.on_accent;
            t.secondary = p.surface;
            t.secondary_hover = hover;
            t.secondary_active = active;
            t.secondary_foreground = p.foreground;
            t.muted = p.surface;
            t.muted_foreground = p.secondary;
            t.accent = p.selection;
            t.accent_foreground = p.foreground;
            // Menus and dropdowns sit over content: keep them opaque.
            t.popover = p.solid;
            t.popover_foreground = p.foreground;

            t.button = p.surface;
            t.button_hover = hover;
            t.button_active = active;
            t.button_foreground = p.foreground;
            t.button_primary = p.accent;
            t.button_primary_hover = p.accent.opacity(0.9);
            t.button_primary_active = p.accent.opacity(0.8);
            t.button_primary_foreground = p.on_accent;
            t.button_secondary = p.selected_fill();
            t.button_secondary_hover = hover;
            t.button_secondary_active = active;
            t.button_secondary_foreground = p.foreground;
            t.button_danger = p.danger;
            t.button_danger_hover = p.danger.opacity(0.9);
            t.button_danger_active = p.danger.opacity(0.8);
            t.button_danger_foreground = p.on_accent;

            t.danger = p.danger;
            t.danger_hover = p.danger.opacity(0.9);
            t.danger_active = p.danger.opacity(0.8);
            t.danger_foreground = p.on_accent;
            t.success = p.success;
            t.warning = p.warning;

            t.colors.list = p.background;
            t.list_hover = hover;
            t.list_active = p.selected_fill();
            t.list_active_border = p.accent;
            t.list_even = p.background;
            t.list_head = p.surface;
            t.table = p.background;
            t.table_hover = hover;
            t.table_active = p.selected_fill();
            t.table_active_border = p.accent;
            t.table_even = p.background;
            t.table_head = p.surface;
            t.table_head_foreground = p.secondary;
            t.table_row_border = p.divider();

            t.sidebar = p.surface;
            t.sidebar_foreground = p.foreground;
            t.sidebar_border = p.border;
            t.sidebar_accent = p.selected_fill();
            t.sidebar_accent_foreground = p.foreground;
            t.sidebar_primary = p.accent;
            t.sidebar_primary_foreground = p.on_accent;
            t.title_bar = p.surface;
            t.title_bar_border = p.border;

            t.chart_1 = p.chart[0];
            t.chart_2 = p.chart[1];
            t.chart_3 = p.chart[2];
            t.chart_4 = p.chart[3];
            t.chart_5 = p.chart[4];
        });
        let background = self.window_background;
        let changed = cx.try_global::<Palette>().is_none_or(|old| old.window_background != background);
        cx.set_global(self);
        if changed {
            // Windows being updated right now refuse this; their owner sets it.
            for window in cx.windows() {
                let _ = window.update(cx, |_, window, _| window.set_background_appearance(background));
            }
        }
        cx.refresh_windows();
    }
}

fn shadow(color: Hsla, x: f32, y: f32, blur: f32) -> BoxShadow {
    BoxShadow { color, offset: point(px(x), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }
}

/// `a` moved `amount` of the way towards `b`, in sRGB.
fn mix(a: Hsla, b: Hsla, amount: f32) -> Hsla {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    let lerp = |x: f32, y: f32| x + (y - x) * amount;
    gpui_kit::Rgba { r: lerp(a.r, b.r), g: lerp(a.g, b.g), b: lerp(a.b, b.b), a: lerp(a.a, b.a) }.into()
}
