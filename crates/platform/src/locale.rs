//! Which of Arke's languages a system locale stands for: the same rules on every system, fed the
//! locale names each system reports. Which names stand for which language is in `arke_lang`.

/// The locale of Arke's for a system locale name (`zh-HK`, `de-AT`, `pt_PT`), or `None` for a
/// language Arke has no texts in. The rules (Traditional Chinese for TW, HK, MO and Hant,
/// Simplified for the other Chinese ones, Portugal's Portuguese as Brazilian) are the entries of
/// [`arke_lang::LANGS`].
pub(crate) fn display_locale_for(name: &str) -> Option<&'static str> {
    arke_lang::for_system(name).map(|lang| lang.code)
}

/// [`display_locale_for`], with English for a language Arke has no texts in, as the systems'
/// `system_locale` has it.
#[cfg(test)]
fn locale_for(system: &str) -> &'static str {
    display_locale_for(system).unwrap_or(arke_lang::FALLBACK)
}

/// Locale text is laid out in for UI language `ui` on a system whose user locale is `system`
/// (as the system's `user_locale_name` reports it), or `None` to keep the system's.
///
/// DirectWrite picks the font for characters the UI font lacks by this locale, and Han characters
/// shared by Chinese, Japanese and Korean take its shapes (U+7F29 in 「压缩」 is drawn
/// Traditional under `zh-TW`). A CJK UI language sets its own locale unless the system's is
/// already of that language and script, which keeps its region (`zh-HK` for a Traditional UI on
/// a Hong Kong system). Other UI languages keep the system's: the file names on it are most
/// likely written in its language.
pub fn text_locale(ui: &str, system: &str) -> Option<&'static str> {
    let lang = arke_lang::find(ui)?;
    let own = lang.text_locale?;
    // The system's own locale is of this language, with a region or script it keeps. A bare
    // language says no script where the entry says so (`zh`).
    let has_region = system.contains(['-', '_']);
    let same = arke_lang::for_system(system) == Some(lang) && (own.bare_counts || has_region);
    (!same).then_some(own.tag)
}

#[cfg(test)]
mod tests {
    use super::{display_locale_for, locale_for, text_locale};

    #[test]
    fn display_language_without_a_translation_is_none() {
        assert_eq!(display_locale_for("en-US"), Some("en"));
        assert_eq!(display_locale_for("zh-TW"), None);
        assert_eq!(display_locale_for("fr-FR"), None);
        assert_eq!(display_locale_for("nl-NL"), None);
    }

    /// English keeps the system's text locale.
    #[test]
    fn maps_ui_languages_to_text_locales() {
        for system in ["en-US", "zh-CN", "ja-JP", "ko-KR", "de-DE", ""] {
            assert_eq!(text_locale("en", system), None, "{system}");
        }
    }

    /// Every entry of the list works through the three functions: its code is its own locale,
    /// and its text locale is the entry's, for a system that isn't of its language.
    #[test]
    fn every_language_of_the_list_is_mapped() {
        for lang in arke_lang::LANGS {
            assert_eq!(locale_for(lang.code), lang.code);
            assert_eq!(display_locale_for(lang.code), Some(lang.code));
            assert_eq!(
                text_locale(lang.code, "xx-XX"),
                lang.text_locale.map(|own| own.tag),
                "{}",
                lang.code
            );
        }
    }

    #[test]
    fn maps_system_locales_to_ui_languages() {
        for en in [
            "en-US",
            "EN-us",
            "",
            "zh-TW",
            "de-DE",
            "ja-JP",
            "fr-FR",
            "nl-NL",
        ] {
            assert_eq!(locale_for(en), "en", "{en}");
        }
    }
}