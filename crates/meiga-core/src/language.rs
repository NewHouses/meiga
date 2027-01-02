//! The language of the texts that Meiga shows: English or Galician.
//!
//! Each text is written in both languages where it is used, with [`pick`] for
//! a fixed one and [`phrase!`](crate::phrase) for one with values, so that a
//! text cannot exist in one language only. The language is of the whole
//! process, because the threads of the sessions write texts too.
//!
//! The Galician texts use the forms "pór", "voltar" and "eiquí", and the
//! endings "-ábel" and "-ábeis".

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

/// A language that Meiga has its texts in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Galician,
}

impl Language {
    /// The name of the language in the configuration file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Galician => "galician",
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// The language of this thread inside [`with`], instead of the one of
    /// the process.
    static OWN: Cell<Option<Language>> = const { Cell::new(None) };
}

/// The language that the texts are in now.
#[must_use]
pub fn current() -> Language {
    OWN.get()
        .unwrap_or_else(|| match CURRENT.load(Ordering::Relaxed) {
            0 => Language::English,
            _ => Language::Galician,
        })
}

/// Changes the language of the process or, inside [`with`], the one of the
/// thread until [`with`] ends.
pub fn set(language: Language) {
    if OWN.get().is_some() {
        OWN.set(Some(language));
    } else {
        CURRENT.store(language as u8, Ordering::Relaxed);
    }
}

/// Runs `work` with the texts of this thread in `language`.
pub fn with<T>(language: Language, work: impl FnOnce() -> T) -> T {
    struct Restore(Option<Language>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OWN.set(self.0);
        }
    }
    let _restore = Restore(OWN.replace(Some(language)));
    work()
}

/// The text of the current language.
#[must_use]
pub fn pick(english: &'static str, galician: &'static str) -> &'static str {
    match current() {
        Language::English => english,
        Language::Galician => galician,
    }
}

/// Formats the text of the current language: the English format string, the
/// Galician one and the values of both, as in [`format!`].
#[macro_export]
macro_rules! phrase {
    ($english:literal, $galician:literal $(, $value:expr)* $(,)?) => {
        match $crate::language::current() {
            $crate::language::Language::English => ::std::format!($english $(, $value)*),
            $crate::language::Language::Galician => ::std::format!($galician $(, $value)*),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_changes_the_texts_of_its_thread_and_restores_them() {
        let count = 2;
        let text = || phrase!("{count} tabs in {}", "{count} tabs en {}", "a");
        assert_eq!(text(), "2 tabs in a");
        with(Language::Galician, || {
            assert_eq!(text(), "2 tabs en a");
            assert_eq!(pick("Close", "Pechar"), "Pechar");
            let other = std::thread::spawn(current).join().unwrap();
            assert_eq!(other, Language::English);
            set(Language::English);
            assert_eq!(text(), "2 tabs in a");
            with(Language::Galician, || assert_eq!(text(), "2 tabs en a"));
            assert_eq!(text(), "2 tabs in a");
        });
        let panicked = std::panic::catch_unwind(|| with(Language::Galician, || panic!("x")));
        assert!(panicked.is_err());
        assert_eq!(current(), Language::English);
    }
}
