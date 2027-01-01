//! Whether the apps are dark or light in Windows, which meiga follows with
//! `mode = "system"` in `config.toml` (subphase 10.2, ADR 0067). The user
//! chooses it in the settings of Windows, in Personalization › Colors.
//!
//! The registry has it, where Chromium reads it too: the function of the
//! Windows Runtime that says it would bring its DLLs to meiga for a number.
//! When it changes, Windows sends `WM_SETTINGCHANGE` to all the windows, with
//! the text "ImmersiveColorSet", and so it does when other colours change,
//! several times for each change.

use meiga_core::theme::Scheme;
use windows_sys::Win32::Foundation::{LPARAM, WPARAM};
use windows_sys::Win32::System::Registry::HKEY_CURRENT_USER;

use crate::profiles::dword_value;
use crate::wide;

/// The key of the colours that the user chose, under the one of the user.
const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// Its value for the apps: 0 if they are dark.
const APPS_USE_LIGHT_THEME: &str = "AppsUseLightTheme";

/// The text of the message that says that the colours changed.
const CHANGED: &str = "ImmersiveColorSet";

/// Whether the apps are dark or light in Windows now.
pub fn app_scheme() -> Scheme {
    scheme(dword_value(
        HKEY_CURRENT_USER,
        PERSONALIZE,
        APPS_USE_LIGHT_THEME,
    ))
}

/// What the value of the registry says. Without it, as in a Windows where
/// the user never chose it, the apps are light.
const fn scheme(light: Option<u32>) -> Scheme {
    match light {
        Some(0) => Scheme::Dark,
        _ => Scheme::Light,
    }
}

/// Whether a `WM_SETTINGCHANGE` with these arguments says that the colours of
/// Windows changed.
///
/// # Safety
///
/// `lparam` must be 0, or a text that ends with a null character.
pub(crate) unsafe fn changed(wparam: WPARAM, lparam: LPARAM) -> bool {
    let text = lparam as *const u16;
    wparam == 0
        && !text.is_null()
        && wide(CHANGED)
            .iter()
            .enumerate()
            // SAFETY: the characters before this one are those of `CHANGED`,
            // and none of them is the null one that ends the text.
            .all(|(index, &character)| unsafe { *text.add(index) } == character)
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::WindowsAndMessaging::SPI_SETWORKAREA;

    use super::*;

    #[test]
    fn the_apps_are_light_unless_windows_says_that_they_are_dark() {
        assert_eq!(scheme(Some(0)), Scheme::Dark);
        assert_eq!(scheme(Some(1)), Scheme::Light);
        assert_eq!(scheme(None), Scheme::Light);
        // What this Windows says.
        let light = dword_value(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "AppsUseLightTheme",
        );
        let dark = light == Some(0);
        assert_eq!(app_scheme() == Scheme::Dark, dark, "{light:?}");
    }

    #[test]
    fn only_the_message_of_the_colours_says_that_they_changed() {
        let says = |wparam: WPARAM, text: &str| {
            let text = wide(text);
            // SAFETY: the text ends with a null character.
            unsafe { changed(wparam, text.as_ptr() as LPARAM) }
        };
        assert!(says(0, "ImmersiveColorSet"));
        for other in [
            "",
            "intl",
            "Environment",
            "ImmersiveColor",
            "ImmersiveColorSet2",
            "immersivecolorset",
        ] {
            assert!(!says(0, other), "{other:?}");
        }
        assert!(!says(SPI_SETWORKAREA as WPARAM, "ImmersiveColorSet"));
        // SAFETY: there is no text.
        assert!(!unsafe { changed(0, 0) });
    }
}
