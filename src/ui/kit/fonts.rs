//! Fonts: the families bundled with the app for its theme styles, any fonts
//! the user drops into the data folder, and the list offered in Settings.
//!
//! GPUI ignores variation axes, so only static font files are bundled: one
//! file per weight. All are under the SIL Open Font License (see each
//! folder's OFL.txt under `assets/fonts`).
use gpui_kit::App;
use std::borrow::Cow;
use std::path::PathBuf;

macro_rules! bundled {
    ($($path:literal),* $(,)?) => {
        [$(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/", $path)) as &'static [u8]),*]
    };
}

const BUNDLED: [&[u8]; 22] = bundled![
    "barlow/Barlow-Regular.ttf",
    "barlow/Barlow-Medium.ttf",
    "barlow/Barlow-SemiBold.ttf",
    "barlow/Barlow-Bold.ttf",
    "firasans/FiraSans-Regular.ttf",
    "firasans/FiraSans-Medium.ttf",
    "firasans/FiraSans-SemiBold.ttf",
    "ibmplexmono/IBMPlexMono-Regular.ttf",
    "ibmplexmono/IBMPlexMono-Medium.ttf",
    "ibmplexmono/IBMPlexMono-SemiBold.ttf",
    "ibmplexmono/IBMPlexMono-Bold.ttf",
    "ibmplexserif/IBMPlexSerif-Regular.ttf",
    "ibmplexserif/IBMPlexSerif-SemiBold.ttf",
    "ibmplexserif/IBMPlexSerif-Bold.ttf",
    "kalam/Kalam-Regular.ttf",
    "kalam/Kalam-Bold.ttf",
    "poppins/Poppins-Regular.ttf",
    "poppins/Poppins-Medium.ttf",
    "poppins/Poppins-SemiBold.ttf",
    "poppins/Poppins-Bold.ttf",
    "spacemono/SpaceMono-Regular.ttf",
    "spacemono/SpaceMono-Bold.ttf",
];

/// Family names of the bundled fonts, as the theme styles refer to them.
pub const BARLOW: &str = "Barlow";
pub const FIRA_SANS: &str = "Fira Sans";
pub const PLEX_MONO: &str = "IBM Plex Mono";
pub const PLEX_SERIF: &str = "IBM Plex Serif";
pub const KALAM: &str = "Kalam";
pub const POPPINS: &str = "Poppins";
pub const SPACE_MONO: &str = "Space Mono";

/// Register the bundled fonts. Cheap enough to call in tests.
pub fn load_bundled(cx: &mut App) {
    let fonts = BUNDLED.iter().map(|bytes| Cow::Borrowed(*bytes)).collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("Cannot load the bundled fonts: {error}");
    }
}

/// Register the bundled fonts and every font file in [`user_font_dir`].
pub fn load(cx: &mut App) {
    load_bundled(cx);
    for path in user_font_files() {
        // One at a time, so one broken file does not take the others with it.
        let loaded = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| cx.text_system().add_fonts(vec![Cow::Owned(bytes)]).map_err(|e| e.to_string()));
        if let Err(error) = loaded {
            eprintln!("Cannot load font {}: {error}", path.display());
        }
    }
}

/// Where the user can put extra .ttf, .otf or .ttc files for the app to load.
pub fn user_font_dir() -> PathBuf {
    chelete_lib::database::data_dir().join("fonts")
}

fn user_font_files() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(user_font_dir()) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| is_font_file(path))
        .collect();
    files.sort();
    files
}

fn is_font_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
}

/// Every font family the app can draw with, sorted, without GPUI's
/// internal aliases such as `.SystemUIFont`.
pub fn families(cx: &App) -> Vec<String> {
    let mut names: Vec<String> = cx
        .text_system()
        .all_font_names()
        .into_iter()
        .filter(|name| !name.starts_with('.') && !name.trim().is_empty())
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    names
}

/// Whether `family` can be drawn with. A platform that lists no fonts at
/// all (the headless test one) cannot tell, so any family is taken on trust.
pub fn is_installed(family: &str, cx: &App) -> bool {
    let names = cx.text_system().all_font_names();
    names.is_empty() || names.iter().any(|name| name == family)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn only_font_files_are_picked_up() {
        assert!(is_font_file(Path::new("a/Inter.ttf")));
        assert!(is_font_file(Path::new("Inter.OTF")));
        assert!(is_font_file(Path::new("Noto.ttc")));
        assert!(!is_font_file(Path::new("OFL.txt")));
        assert!(!is_font_file(Path::new("Inter.woff2")));
        assert!(!is_font_file(Path::new("ttf")));
    }

    #[test]
    fn every_bundled_file_is_a_truetype_font() {
        for (i, bytes) in BUNDLED.iter().enumerate() {
            assert_eq!(&bytes[..4], &[0, 1, 0, 0], "bundled font {i} is not TrueType");
        }
    }
}
