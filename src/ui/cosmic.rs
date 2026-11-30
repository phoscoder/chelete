//! COSMIC desktop integration.
//!
//! Under a COSMIC session the Omarchy palette files do not exist, so the app
//! would fall back to Tokyo Night. Instead, read the active COSMIC theme with
//! libcosmic's `cosmic-theme` crate, project it onto the gpui-omarchy palette
//! the rest of the UI is styled with, and follow light/dark switches and theme
//! edits made in COSMIC Settings.

/// True when the session runs the COSMIC desktop.
///
/// `XDG_CURRENT_DESKTOP` is a colon-separated list such as `COSMIC` or
/// `pop:COSMIC`.
pub fn is_session() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|value| names_cosmic(&value))
}

fn names_cosmic(desktops: &str) -> bool {
    desktops.split(':').any(|name| name.trim().eq_ignore_ascii_case("cosmic"))
}

#[cfg(target_os = "linux")]
pub use imp::{follow, is_following, window_background};

/// COSMIC is Linux-only; elsewhere there is nothing to follow.
#[cfg(not(target_os = "linux"))]
pub fn follow(_cx: &mut gpui_kit::App) {}

#[cfg(not(target_os = "linux"))]
pub fn is_following(_cx: &gpui_kit::App) -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub fn window_background(_cx: &gpui_kit::App) -> gpui_kit::WindowBackgroundAppearance {
    gpui_kit::WindowBackgroundAppearance::Opaque
}

#[cfg(target_os = "linux")]
mod imp {
    use cosmic_theme::palette::Srgba;
    use cosmic_theme::{Theme as CosmicTheme, ThemeMode};
    use gpui_kit::base::ThemeAppearance;
    use gpui_kit::{App, Global, Hsla, Rgba, Task, WindowBackgroundAppearance};
    use gpui_omarchy::Theme;

    /// Keeps the config watchers and the reload task alive.
    struct CosmicWatcher {
        _watchers: Vec<Box<dyn std::any::Any>>,
        _task: Task<()>,
    }
    impl Global for CosmicWatcher {}

    /// Whether COSMIC's "frosted windows" setting is on for the active theme.
    struct Frosted(bool);
    impl Global for Frosted {}

    /// The window background COSMIC asks apps for: see-through and blurred
    /// when frosted windows are on.
    pub fn window_background(cx: &App) -> WindowBackgroundAppearance {
        match cx.try_global::<Frosted>() {
            Some(Frosted(true)) => WindowBackgroundAppearance::Blurred,
            _ => WindowBackgroundAppearance::Opaque,
        }
    }

    fn apply(theme: Theme, frosted: bool, cx: &mut App) {
        let changed = cx.try_global::<Frosted>().is_none_or(|f| f.0 != frosted);
        cx.set_global(Frosted(frosted));
        // `apply` also stops gpui-omarchy following the (absent) Omarchy theme.
        theme.apply(cx);
        if changed {
            let background = window_background(cx);
            for window in cx.windows() {
                let _ = window.update(cx, |_, window, _| window.set_background_appearance(background));
            }
        }
    }

    /// Whether the palette currently comes from COSMIC.
    pub fn is_following(cx: &App) -> bool {
        cx.has_global::<CosmicWatcher>()
    }

    /// Apply the current COSMIC theme and re-apply it whenever the mode or
    /// either theme variant changes on disk.
    pub fn follow(cx: &mut App) {
        // Register watchers before reading so a change during startup is not missed.
        let (sender, events) = async_channel::bounded::<()>(1);
        let watchers: Vec<_> = [
            ThemeMode::config(),
            CosmicTheme::dark_config(),
            CosmicTheme::light_config(),
        ]
        .into_iter()
        .filter_map(|config| {
            let sender = sender.clone();
            config
                .and_then(|config| {
                    config.watch(move |_, _| {
                        let _ = sender.try_send(());
                    })
                })
                .inspect_err(|error| eprintln!("Cannot watch COSMIC theme: {error}"))
                .ok()
                .map(|watcher| Box::new(watcher) as Box<dyn std::any::Any>)
        })
        .collect();

        let mut previous = active_theme();
        apply(previous.0.clone(), previous.1, cx);

        let task = cx.spawn(async move |cx| {
            while events.recv().await.is_ok() {
                let next = cx.background_executor().spawn(async { active_theme() }).await;
                if next != previous {
                    previous = next.clone();
                    let _ = cx.update(|cx| apply(next.0, next.1, cx));
                }
            }
        });
        cx.set_global(CosmicWatcher { _watchers: watchers, _task: task });
    }

    /// The active COSMIC theme, or COSMIC's default when its config is unreadable,
    /// and whether its windows are frosted.
    fn active_theme() -> (Theme, bool) {
        let theme = CosmicTheme::get_active().unwrap_or_else(|(errors, fallback)| {
            for error in errors.iter().filter(|e| e.is_err()) {
                eprintln!("Cannot read COSMIC theme: {error}");
            }
            fallback
        });
        (from_cosmic(&theme), theme.frosted_windows)
    }

    pub(super) fn from_cosmic(c: &CosmicTheme) -> Theme {
        // With frosted windows on, the window background takes COSMIC's
        // translucent variant; panels and popovers stay solid.
        let background = hsla(c.background(c.frosted_windows).base);
        let foreground = hsla(c.on_bg_color());
        let accent = hsla(c.accent_color());
        let p = &c.palette;
        let candidates = [
            p.accent_purple,
            p.accent_green,
            p.accent_orange,
            p.accent_blue,
            p.accent_pink,
            p.accent_yellow,
            p.accent_indigo,
            p.accent_red,
        ]
        .map(hsla);
        Theme {
            name: format!("COSMIC {}", c.name).into(),
            appearance: if c.is_dark { ThemeAppearance::Dark } else { ThemeAppearance::Light },
            background,
            surface: hsla(c.primary_container_color()),
            inset: hsla(c.secondary_container_color()),
            foreground,
            secondary: mix(foreground, background, 0.3),
            bright: hsla(c.on_primary_container_color()),
            accent,
            on_accent: hsla(c.on_accent_color()),
            selection: hsla(c.background(false).component.selected),
            border: hsla(c.bg_divider()),
            danger: hsla(c.destructive_color()),
            warning: hsla(c.warning_color()),
            success: hsla(c.success_color()),
            chart: chart_palette(accent, &candidates),
            font: c.font.family.clone().into(),
            mono_font: c.mono_font.family.clone().into(),
        }
    }

    /// The accent first, then palette hues distinct from it.
    fn chart_palette(accent: Hsla, candidates: &[Hsla]) -> [Hsla; 5] {
        let mut chart = [accent; 5];
        let distinct = candidates.iter().filter(|c| {
            let d = (c.h - accent.h).abs();
            d.min(1. - d) > 0.06
        });
        for (slot, color) in chart[1..].iter_mut().zip(distinct) {
            *slot = *color;
        }
        chart
    }

    fn hsla(c: Srgba) -> Hsla {
        Rgba { r: c.red, g: c.green, b: c.blue, a: c.alpha }.into()
    }

    /// `a` moved `amount` of the way towards `b`, in sRGB.
    fn mix(a: Hsla, b: Hsla, amount: f32) -> Hsla {
        let (a, b) = (a.to_rgb(), b.to_rgb());
        let lerp = |x: f32, y: f32| x + (y - x) * amount;
        Rgba { r: lerp(a.r, b.r), g: lerp(a.g, b.g), b: lerp(a.b, b.b), a: lerp(a.a, b.a) }.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cosmic_in_the_desktop_list() {
        assert!(names_cosmic("COSMIC"));
        assert!(names_cosmic("pop:COSMIC"));
        assert!(names_cosmic("cosmic"));
        assert!(!names_cosmic("GNOME"));
        assert!(!names_cosmic("Hyprland"));
        assert!(!names_cosmic(""));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn maps_cosmic_defaults_onto_the_palette() {
        use gpui_kit::base::ThemeAppearance;
        let dark = imp::from_cosmic(&cosmic_theme::Theme::dark_default());
        assert_eq!(dark.appearance, ThemeAppearance::Dark);
        assert!(dark.foreground.l > dark.background.l, "dark themes have light text");
        assert_eq!(dark.chart[0], dark.accent, "charts lead with the accent");
        assert!(!dark.font.is_empty() && !dark.mono_font.is_empty());

        let light = imp::from_cosmic(&cosmic_theme::Theme::light_default());
        assert_eq!(light.appearance, ThemeAppearance::Light);
        assert!(light.foreground.l < light.background.l, "light themes have dark text");
        assert_eq!(light.background.a, 1., "backgrounds stay opaque");
    }
}

