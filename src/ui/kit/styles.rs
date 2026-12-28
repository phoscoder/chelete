//! Theme styles: complete looks chosen in Settings, each a [`Palette`] with
//! its own colours, fonts, corners, border weight and shadows. The
//! [`Appearance`] global holds the chosen style and font overrides.
use super::fonts::{self, BARLOW, FIRA_SANS, KALAM, PLEX_MONO, PLEX_SERIF, POPPINS, SPACE_MONO};
use super::palette::{Elevation, Palette};
use gpui_kit::{px, rgb, rgba, App, Global, Hsla, SharedString, WindowBackgroundAppearance};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeStyle {
    /// gpui-kit's own theme, light or dark with the system.
    #[default]
    System,
    SoftNeubrutalism,
    Neubrutalism,
    Editorial,
    Swiss,
    Glass,
    HandDrawn,
    Terminal,
    LinearDark,
}

impl ThemeStyle {
    pub const ALL: [ThemeStyle; 9] = [
        ThemeStyle::System,
        ThemeStyle::SoftNeubrutalism,
        ThemeStyle::Neubrutalism,
        ThemeStyle::Editorial,
        ThemeStyle::Swiss,
        ThemeStyle::Glass,
        ThemeStyle::HandDrawn,
        ThemeStyle::Terminal,
        ThemeStyle::LinearDark,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ThemeStyle::System => "system",
            ThemeStyle::SoftNeubrutalism => "soft-neubrutalism",
            ThemeStyle::Neubrutalism => "neubrutalism",
            ThemeStyle::Editorial => "editorial",
            ThemeStyle::Swiss => "swiss",
            ThemeStyle::Glass => "glass",
            ThemeStyle::HandDrawn => "hand-drawn",
            ThemeStyle::Terminal => "terminal",
            ThemeStyle::LinearDark => "linear-dark",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeStyle::System => "System",
            ThemeStyle::SoftNeubrutalism => "Soft Neubrutalism",
            ThemeStyle::Neubrutalism => "Neubrutalism",
            ThemeStyle::Editorial => "Editorial",
            ThemeStyle::Swiss => "Minimal / Swiss",
            ThemeStyle::Glass => "Glassmorphism",
            ThemeStyle::HandDrawn => "Hand Drawn",
            ThemeStyle::Terminal => "Terminal",
            ThemeStyle::LinearDark => "Linear Dark",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ThemeStyle::System => "Light or dark with the system",
            ThemeStyle::SoftNeubrutalism => "Pastel colours, bold outlines, offset shadows",
            ThemeStyle::Neubrutalism => "Thick black borders, hard shadows, loud colour",
            ThemeStyle::Editorial => "Serif type on warm paper, like a printed page",
            ThemeStyle::Swiss => "White space, a grotesk, one red accent",
            ThemeStyle::Glass => "Frosted, see-through window over the desktop",
            ThemeStyle::HandDrawn => "Handwritten type, inked outlines",
            ThemeStyle::Terminal => "Phosphor green monospace on black",
            ThemeStyle::LinearDark => "Quiet dark greys with an indigo accent",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL.into_iter().find(|s| s.key() == key).unwrap_or_default()
    }

    /// The palette for this style. `System` reads the system appearance.
    pub fn palette(self, cx: &mut App) -> Palette {
        match self {
            ThemeStyle::System => Palette::component_default(cx),
            ThemeStyle::SoftNeubrutalism => Tokens {
                name: "Soft Neubrutalism",
                dark: false,
                background: rgb(0xFFF6EA).into(),
                surface: rgb(0xFFFFFF).into(),
                foreground: rgb(0x1F1A17).into(),
                secondary: rgb(0x6B625A).into(),
                accent: rgb(0xFF9F7A).into(),
                on_accent: rgb(0x1F1A17).into(),
                border: rgb(0x1F1A17).into(),
                danger: rgb(0xE5484D).into(),
                warning: rgb(0xF5A524).into(),
                success: rgb(0x2E9E5B).into(),
                chart: [0xFF9F7A, 0x7CC8F5, 0x9BD86B, 0xF7C948, 0xB9A6F5],
                font: POPPINS,
                mono_font: PLEX_MONO,
                radius: 8.,
                radius_lg: 14.,
                border_width: 2.,
                elevation: Elevation::Hard(3.),
            }
            .palette(),
            ThemeStyle::Neubrutalism => Tokens {
                name: "Neubrutalism",
                dark: false,
                background: rgb(0xFFF4D6).into(),
                surface: rgb(0xFFFFFF).into(),
                foreground: rgb(0x000000).into(),
                secondary: rgb(0x3F3F46).into(),
                accent: rgb(0xFFD400).into(),
                on_accent: rgb(0x000000).into(),
                border: rgb(0x000000).into(),
                danger: rgb(0xFF3B30).into(),
                warning: rgb(0xFF8A00).into(),
                success: rgb(0x14A44D).into(),
                chart: [0xFFD400, 0xFF5C8A, 0x3B82F6, 0x22C55E, 0xA855F7],
                font: SPACE_MONO,
                mono_font: SPACE_MONO,
                radius: 0.,
                radius_lg: 0.,
                border_width: 3.,
                elevation: Elevation::Hard(5.),
            }
            .palette(),
            ThemeStyle::Editorial => Tokens {
                name: "Editorial",
                dark: false,
                background: rgb(0xF6F1E7).into(),
                surface: rgb(0xFBF8F2).into(),
                foreground: rgb(0x1B1A18).into(),
                secondary: rgb(0x6B6459).into(),
                accent: rgb(0xA4262C).into(),
                on_accent: rgb(0xFFFFFF).into(),
                border: rgb(0xD8D0C0).into(),
                danger: rgb(0xA4262C).into(),
                warning: rgb(0xB7791F).into(),
                success: rgb(0x3F6B3A).into(),
                chart: [0xA4262C, 0x1F3A5F, 0xC08A2E, 0x4F6D4A, 0x7A5C8F],
                font: PLEX_SERIF,
                mono_font: PLEX_MONO,
                radius: 2.,
                radius_lg: 2.,
                border_width: 1.,
                elevation: Elevation::Flat,
            }
            .palette(),
            ThemeStyle::Swiss => Tokens {
                name: "Minimal / Swiss",
                dark: false,
                background: rgb(0xFFFFFF).into(),
                surface: rgb(0xFFFFFF).into(),
                foreground: rgb(0x0A0A0A).into(),
                secondary: rgb(0x737373).into(),
                accent: rgb(0xE30613).into(),
                on_accent: rgb(0xFFFFFF).into(),
                border: rgb(0xE5E5E5).into(),
                danger: rgb(0xE30613).into(),
                warning: rgb(0xF2A900).into(),
                success: rgb(0x00875A).into(),
                chart: [0xE30613, 0x0A0A0A, 0x0057B8, 0xF2A900, 0x8C8C8C],
                font: BARLOW,
                mono_font: PLEX_MONO,
                radius: 0.,
                radius_lg: 0.,
                border_width: 1.,
                elevation: Elevation::Flat,
            }
            .palette(),
            ThemeStyle::Glass => {
                let mut p = Tokens {
                    name: "Glassmorphism",
                    dark: true,
                    background: rgba(0x141626A6).into(),
                    surface: rgba(0xFFFFFF14).into(),
                    foreground: rgb(0xF5F7FF).into(),
                    secondary: rgb(0xAAB1C9).into(),
                    accent: rgb(0x8C9EFF).into(),
                    on_accent: rgb(0x0B0D1A).into(),
                    border: rgba(0xFFFFFF29).into(),
                    danger: rgb(0xFF6B81).into(),
                    warning: rgb(0xFFC56B).into(),
                    success: rgb(0x5EE0A0).into(),
                    chart: [0x8C9EFF, 0x5EE0E0, 0xFF9ECF, 0xFFC56B, 0x5EE0A0],
                    font: POPPINS,
                    mono_font: PLEX_MONO,
                    radius: 10.,
                    radius_lg: 18.,
                    border_width: 1.,
                    elevation: Elevation::Soft,
                }
                .palette();
                p.solid = rgb(0x1A1D30).into();
                p.window_background = WindowBackgroundAppearance::Blurred;
                p
            }
            ThemeStyle::HandDrawn => Tokens {
                name: "Hand Drawn",
                dark: false,
                background: rgb(0xFDFAF3).into(),
                surface: rgb(0xFFFFFF).into(),
                foreground: rgb(0x2B2B2B).into(),
                secondary: rgb(0x6E6A64).into(),
                accent: rgb(0x2F6FDB).into(),
                on_accent: rgb(0xFFFFFF).into(),
                border: rgb(0x2B2B2B).into(),
                danger: rgb(0xD64545).into(),
                warning: rgb(0xE8A33D).into(),
                success: rgb(0x3D9A5B).into(),
                chart: [0x2F6FDB, 0xE4572E, 0x3D9A5B, 0xF2C14E, 0x8E5BD9],
                font: KALAM,
                mono_font: PLEX_MONO,
                radius: 10.,
                radius_lg: 16.,
                border_width: 2.,
                elevation: Elevation::Hard(2.),
            }
            .palette(),
            ThemeStyle::Terminal => Tokens {
                name: "Terminal",
                dark: true,
                background: rgb(0x0A0E0A).into(),
                surface: rgb(0x0F150F).into(),
                foreground: rgb(0xB5F2AC).into(),
                secondary: rgb(0x5E8F58).into(),
                accent: rgb(0x4AF626).into(),
                on_accent: rgb(0x0A0E0A).into(),
                border: rgb(0x23402A).into(),
                danger: rgb(0xFF5555).into(),
                warning: rgb(0xF1FA8C).into(),
                success: rgb(0x50FA7B).into(),
                chart: [0x4AF626, 0x00D7FF, 0xFFB000, 0xFF5FD7, 0xAF87FF],
                font: PLEX_MONO,
                mono_font: PLEX_MONO,
                radius: 0.,
                radius_lg: 0.,
                border_width: 1.,
                elevation: Elevation::Flat,
            }
            .palette(),
            ThemeStyle::LinearDark => Tokens {
                name: "Linear Dark",
                dark: true,
                background: rgb(0x08090A).into(),
                surface: rgb(0x111214).into(),
                foreground: rgb(0xF7F8F8).into(),
                secondary: rgb(0x8A8F98).into(),
                accent: rgb(0x5E6AD2).into(),
                on_accent: rgb(0xFFFFFF).into(),
                border: rgb(0x23252A).into(),
                danger: rgb(0xEB5757).into(),
                warning: rgb(0xF2994A).into(),
                success: rgb(0x4CB782).into(),
                chart: [0x5E6AD2, 0x26B5CE, 0xF2994A, 0x4CB782, 0xEB5757],
                font: FIRA_SANS,
                mono_font: PLEX_MONO,
                radius: 6.,
                radius_lg: 10.,
                border_width: 1.,
                elevation: Elevation::Soft,
            }
            .palette(),
        }
    }
}

/// What a style specifies; the rest of the palette follows from it.
struct Tokens {
    name: &'static str,
    dark: bool,
    background: Hsla,
    surface: Hsla,
    foreground: Hsla,
    secondary: Hsla,
    accent: Hsla,
    on_accent: Hsla,
    /// Control and card borders.
    border: Hsla,
    danger: Hsla,
    warning: Hsla,
    success: Hsla,
    chart: [u32; 5],
    font: &'static str,
    mono_font: &'static str,
    radius: f32,
    radius_lg: f32,
    border_width: f32,
    elevation: Elevation,
}

impl Tokens {
    fn palette(self) -> Palette {
        Palette {
            name: self.name.into(),
            dark: self.dark,
            background: self.background,
            solid: self.background,
            surface: self.surface,
            foreground: self.foreground,
            secondary: self.secondary,
            bright: self.foreground,
            accent: self.accent,
            on_accent: self.on_accent,
            selection: self.accent.opacity(0.3),
            border: self.border,
            danger: self.danger,
            warning: self.warning,
            success: self.success,
            chart: self.chart.map(|c| rgb(c).into()),
            font: self.font.into(),
            mono_font: self.mono_font.into(),
            radius: px(self.radius),
            radius_lg: px(self.radius_lg),
            border_width: px(self.border_width),
            card_border: self.border,
            elevation: self.elevation,
            window_background: WindowBackgroundAppearance::Opaque,
        }
    }
}

/// The chosen style and fonts. Fonts left unset come from the style.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Appearance {
    pub style: ThemeStyle,
    pub font: Option<SharedString>,
    pub mono_font: Option<SharedString>,
}
impl Global for Appearance {}

impl Appearance {
    /// Make this the appearance and restyle the app with it.
    pub fn apply(self, cx: &mut App) {
        cx.set_global(self);
        Self::refresh(cx);
    }

    /// Rebuild the palette from the current appearance, after the system
    /// appearance or the Corners setting changes.
    pub fn refresh(cx: &mut App) {
        let appearance = cx.try_global::<Appearance>().cloned().unwrap_or_default();
        let mut palette = appearance.style.palette(cx);
        // A font that has since been uninstalled falls back to the style's.
        if let Some(font) = appearance.font.filter(|f| fonts::is_installed(f, cx)) {
            palette.font = font;
        }
        if let Some(font) = appearance.mono_font.filter(|f| fonts::is_installed(f, cx)) {
            palette.mono_font = font;
        }
        palette.apply(cx);
    }

    pub fn current(cx: &App) -> Appearance {
        cx.try_global::<Appearance>().cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_and_unknown_keys_fall_back_to_system() {
        for style in ThemeStyle::ALL {
            assert_eq!(ThemeStyle::from_key(style.key()), style);
        }
        assert_eq!(ThemeStyle::from_key("cosmic"), ThemeStyle::System);
    }

    #[gpui_kit::test]
    fn every_style_has_readable_text_and_its_own_look(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            for style in ThemeStyle::ALL {
                let p = style.palette(cx);
                let contrast = (p.foreground.l - p.solid.l).abs();
                assert!(contrast > 0.5, "{style:?}: text barely differs from the background ({contrast})");
                assert_eq!(p.dark, p.foreground.l > p.solid.l, "{style:?}: dark flag matches its colours");
                assert!(!p.font.is_empty() && !p.mono_font.is_empty());
            }
            let brutal = ThemeStyle::Neubrutalism.palette(cx);
            assert!(brutal.bold_borders());
            assert!(matches!(brutal.elevation, Elevation::Hard(_)));
            assert_eq!(
                ThemeStyle::Glass.palette(cx).window_background,
                WindowBackgroundAppearance::Blurred
            );
        });
    }

    #[gpui_kit::test]
    fn font_overrides_replace_the_style_fonts(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            Appearance { style: ThemeStyle::Editorial, font: Some(KALAM.into()), mono_font: None }.apply(cx);
            let p = cx.global::<Palette>();
            assert_eq!(p.font.as_ref(), KALAM);
            assert_eq!(p.mono_font.as_ref(), PLEX_MONO, "unset fonts come from the style");
        });
    }
}
