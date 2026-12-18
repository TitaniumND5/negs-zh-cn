//! Display-only localization. The selected language is fixed at startup so
//! window and font caches never retain a mixture of old and new strings.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[path = "../i18n_pattern.rs"]
mod i18n_pattern;

mod catalog {
    include!(concat!(env!("OUT_DIR"), "/i18n_catalog.rs"));
}

pub use catalog::Key;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Language {
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
    #[default]
    #[serde(rename = "en", other)]
    English,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::SimplifiedChinese];

    pub fn name(self) -> &'static str {
        text(match self {
            Self::English => Key::SettingsLanguageEnglish,
            Self::SimplifiedChinese => Key::SettingsLanguageChinese,
        })
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::SimplifiedChinese => "zh-CN",
        }
    }

    pub fn is_english(&self) -> bool {
        *self == Self::English
    }

    pub fn text(self, key: Key) -> &'static str {
        self.select(key.messages())
    }

    fn select<'a>(self, (english, chinese): (&'a str, Option<&'a str>)) -> &'a str {
        match self {
            Self::English => english,
            Self::SimplifiedChinese => chinese.unwrap_or(english),
        }
    }

    pub fn format(self, key: Key, arguments: &[(&str, &str)]) -> String {
        use i18n_pattern::Part;

        let mut message = String::new();
        for part in i18n_pattern::parts(self.text(key)) {
            match part.expect("message pattern validated during build") {
                Part::Literal(text) => message.push_str(text),
                Part::Argument(name) => {
                    if let Some((_, value)) = arguments.iter().find(|(argument, _)| *argument == name) {
                        message.push_str(value);
                    } else {
                        debug_assert!(false, "missing {name} for {key:?}");
                        message.push('{');
                        message.push_str(name);
                        message.push('}');
                    }
                }
            }
        }
        message
    }
}

static ACTIVE: OnceLock<Language> = OnceLock::new();

pub fn initialize(language: Language) {
    debug_assert!(ACTIVE.get().is_none());
    let _ = ACTIVE.set(language);
}

pub fn active() -> Language {
    ACTIVE.get().copied().unwrap_or_default()
}

pub fn text(key: Key) -> &'static str {
    active().text(key)
}

pub fn format(key: Key, arguments: &[(&str, &str)]) -> String {
    active().format(key, arguments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Preferences;

    #[test]
    fn english_fallback_and_inserted_values_are_verbatim() {
        let language = Language::SimplifiedChinese;
        assert_eq!(language.select(("fallback", None)), "fallback");
        let filename = "D:\\相片\\{literal} & IMG_21.tif";
        assert_eq!(language.format(Key::DialogFileExample, &[("filename", filename)]), format!("例如：{filename}"));
        assert_eq!(Language::English.format(Key::DialogFileExample, &[("filename", filename)]), format!("For example: {filename}"));
    }

    #[test]
    fn language_preference_keeps_existing_settings_and_ignores_unknown_languages() {
        let old = r#"{"inspectorTab":"Lab","inspectorTabChosen":true,"expandedAdjustments":"Output,Print Curves","jpegQuality":81}"#;
        let mut prefs: Preferences = serde_json::from_str(old).unwrap();
        assert_eq!(prefs.language, Language::English);
        assert!(serde_json::to_value(&prefs).unwrap().get("language").is_none());
        prefs.language = Language::SimplifiedChinese;
        let saved = serde_json::to_value(prefs).unwrap();
        assert_eq!(saved["language"], "zh-CN");
        assert_eq!(saved["inspectorTab"], "Lab");
        assert_eq!(saved["expandedAdjustments"], "Output,Print Curves");
        assert_eq!(saved["jpegQuality"], 81);
        let prefs: Preferences = serde_json::from_value(saved).unwrap();
        assert_eq!(prefs.language, Language::SimplifiedChinese);
        let unknown: Preferences = serde_json::from_str(r#"{"language":"future","jpegQuality":81}"#).unwrap();
        assert_eq!(unknown.language, Language::English);
        assert_eq!(unknown.jpeg_quality, 81);
    }
}
