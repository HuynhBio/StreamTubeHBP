//! Language packs from `TelegramMessenger/TinyASR` and mapping from `AppLanguage`.
use crate::i18n::AppLanguage;

pub const HF_MODELS_BASE: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models";
pub const VAD_URL: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/silero_vad.onnx.gz";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoiceLanguageOption {
    /// Stored in `Settings::voice_search_lang` (e.g. `"vi"`, `"en"`, `"ja"`).
    pub code: &'static str,
    /// Human-readable native/display name shown in Settings dropdown.
    pub label: &'static str,
    /// Pack identifier without `.tzf.gz` (e.g. `"vi"`, `"en-es-it-pt"`).
    pub pack_id: &'static str,
    /// Language code passed to `tinyasr::Session::new(&models, &[asr_lang], ...)`.
    pub asr_lang: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoicePack {
    pub id: &'static str,
    pub label: &'static str,
}

pub const PACKS: &[VoicePack] = &[
    VoicePack { id: "vi", label: "Tiếng Việt" },
    VoicePack { id: "en-es-it-pt", label: "English · Español · Italiano · Português" },
    VoicePack { id: "ja", label: "日本語" },
    VoicePack { id: "zh", label: "中文" },
    VoicePack { id: "ko", label: "한국어" },
    VoicePack { id: "en-ru-uk", label: "Русский · Українська · English" },
    VoicePack { id: "fr-de", label: "Français · Deutsch" },
    VoicePack { id: "id-ms", label: "Bahasa Indonesia · Melayu" },
    VoicePack { id: "th-lo", label: "ไทย · ລາວ" },
    VoicePack { id: "ar", label: "العربية" },
    VoicePack { id: "tr-az", label: "Türkçe · Azərbaycanca" },
    VoicePack { id: "pl-cs-sk", label: "Polski · Čeština · Slovenčina" },
    VoicePack { id: "kk-ky", label: "Қазақша · Кыргызча" },
    VoicePack { id: "hi-mr-ur", label: "हिन्दी · मराठी · اردو" },
    VoicePack { id: "nl-sv-no-da-is-af", label: "Nederlands · Svenska · Norsk · Dansk" },
];

pub const LANGUAGE_OPTIONS: &[VoiceLanguageOption] = &[
    VoiceLanguageOption { code: "vi", label: "Tiếng Việt", pack_id: "vi", asr_lang: "vi" },
    VoiceLanguageOption { code: "en", label: "English", pack_id: "en-es-it-pt", asr_lang: "en" },
    VoiceLanguageOption { code: "ja", label: "日本語", pack_id: "ja", asr_lang: "ja" },
    VoiceLanguageOption { code: "zh-CN", label: "简体中文", pack_id: "zh", asr_lang: "zh" },
    VoiceLanguageOption { code: "zh-TW", label: "繁體中文", pack_id: "zh", asr_lang: "zh" },
    VoiceLanguageOption { code: "ko", label: "한국어", pack_id: "ko", asr_lang: "ko" },
    VoiceLanguageOption { code: "ru", label: "Русский", pack_id: "en-ru-uk", asr_lang: "ru" },
    VoiceLanguageOption { code: "uk", label: "Українська", pack_id: "en-ru-uk", asr_lang: "uk" },
    VoiceLanguageOption { code: "fr", label: "Français", pack_id: "fr-de", asr_lang: "fr" },
    VoiceLanguageOption { code: "de", label: "Deutsch", pack_id: "fr-de", asr_lang: "de" },
    VoiceLanguageOption { code: "es-419", label: "Español", pack_id: "en-es-it-pt", asr_lang: "es" },
    VoiceLanguageOption { code: "pt", label: "Português", pack_id: "en-es-it-pt", asr_lang: "pt" },
    VoiceLanguageOption { code: "it", label: "Italiano", pack_id: "en-es-it-pt", asr_lang: "it" },
    VoiceLanguageOption { code: "id", label: "Bahasa Indonesia", pack_id: "id-ms", asr_lang: "id" },
    VoiceLanguageOption { code: "th", label: "ไทย", pack_id: "th-lo", asr_lang: "th" },
    VoiceLanguageOption { code: "ar", label: "العربية", pack_id: "ar", asr_lang: "ar" },
    VoiceLanguageOption { code: "tr", label: "Türkçe", pack_id: "tr-az", asr_lang: "tr" },
    VoiceLanguageOption { code: "az", label: "Azərbaycanca", pack_id: "tr-az", asr_lang: "az" },
    VoiceLanguageOption { code: "pl", label: "Polski", pack_id: "pl-cs-sk", asr_lang: "pl" },
    VoiceLanguageOption { code: "kk", label: "Қазақша", pack_id: "kk-ky", asr_lang: "kk" },
    VoiceLanguageOption { code: "hi", label: "हिन्दी", pack_id: "hi-mr-ur", asr_lang: "hi" },
    VoiceLanguageOption { code: "nl", label: "Nederlands", pack_id: "nl-sv-no-da-is-af", asr_lang: "nl" },
];

pub fn pack_url(pack_id: &str) -> String {
    format!("{HF_MODELS_BASE}/{pack_id}.tzf.gz")
}

pub fn find_pack(pack_id: &str) -> Option<&'static VoicePack> {
    PACKS.iter().find(|p| p.id == pack_id)
}

fn option_for_app_language(app_lang: AppLanguage) -> &'static VoiceLanguageOption {
    let code = match app_lang {
        AppLanguage::English => "en",
        AppLanguage::SpanishLatinAmerica => "es-419",
        AppLanguage::Russian => "ru",
        AppLanguage::French => "fr",
        AppLanguage::Azerbaijani => "az",
        AppLanguage::Ukrainian => "uk",
        AppLanguage::Kazakh => "kk",
        AppLanguage::German => "de",
        AppLanguage::Turkish => "tr",
        AppLanguage::Vietnamese => "vi",
        AppLanguage::Japanese => "ja",
        AppLanguage::ChineseSimplified => "zh-CN",
        AppLanguage::ChineseTraditional => "zh-TW",
        AppLanguage::Arabic => "ar",
        AppLanguage::Polish => "pl",
        AppLanguage::PortugueseBrazil => "pt",
    };
    LANGUAGE_OPTIONS
        .iter()
        .find(|o| o.code == code)
        .unwrap_or(&LANGUAGE_OPTIONS[1])
}

/// Resolves `(VoicePack, asr_lang_code, display_label)` from `Settings::voice_search_lang`
/// (empty string or unrecognized code falls back to `app_lang`).
pub fn resolve_voice_target(setting_lang: &str, app_lang: AppLanguage) -> (&'static VoicePack, &'static str, &'static str) {
    let trimmed = setting_lang.trim();
    let opt = if trimmed.is_empty() {
        option_for_app_language(app_lang)
    } else {
        LANGUAGE_OPTIONS
            .iter()
            .find(|o| o.code.eq_ignore_ascii_case(trimmed))
            .unwrap_or_else(|| option_for_app_language(app_lang))
    };
    let pack = find_pack(opt.pack_id).unwrap_or(&PACKS[0]);
    (pack, opt.asr_lang, opt.label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_language_maps_to_valid_registered_pack_in_auto_mode() {
        for &(app_lang, _) in AppLanguage::OPTIONS {
            let (pack, asr_lang, label) = resolve_voice_target("", app_lang);
            assert!(!pack.id.is_empty(), "empty pack id for {app_lang:?}");
            assert!(!asr_lang.is_empty(), "empty asr_lang for {app_lang:?}");
            assert!(!label.is_empty(), "empty label for {app_lang:?}");
            assert_eq!(find_pack(pack.id), Some(pack), "pack {} missing from PACKS", pack.id);
            let url = pack_url(pack.id);
            assert!(
                url.starts_with(HF_MODELS_BASE) && url.ends_with(&format!("/{}.tzf.gz", pack.id)),
                "unexpected url {url} for pack {}",
                pack.id
            );
        }
    }

    #[test]
    fn explicit_language_override_resolves_specific_packs_and_falls_back_gracefully() {
        let (vi_pack, vi_lang, _) = resolve_voice_target("vi", AppLanguage::English);
        assert_eq!(vi_pack.id, "vi");
        assert_eq!(vi_lang, "vi");

        let (en_pack, en_lang, _) = resolve_voice_target("en", AppLanguage::Vietnamese);
        assert_eq!(en_pack.id, "en-es-it-pt");
        assert_eq!(en_lang, "en");

        let (ru_pack, ru_lang, _) = resolve_voice_target("ru", AppLanguage::English);
        assert_eq!(ru_pack.id, "en-ru-uk");
        assert_eq!(ru_lang, "ru");

        let (ko_pack, ko_lang, _) = resolve_voice_target("ko", AppLanguage::Vietnamese);
        assert_eq!(ko_pack.id, "ko");
        assert_eq!(ko_lang, "ko");

        // Unknown saved code falls back to active AppLanguage instead of panicking.
        let (fb_pack, fb_lang, _) = resolve_voice_target("nonexistent-lang", AppLanguage::Vietnamese);
        assert_eq!(fb_pack.id, "vi");
        assert_eq!(fb_lang, "vi");
    }

    #[test]
    fn all_language_options_point_to_known_packs() {
        assert!(!LANGUAGE_OPTIONS.is_empty());
        for opt in LANGUAGE_OPTIONS {
            assert!(find_pack(opt.pack_id).is_some(), "option {} references missing pack {}", opt.code, opt.pack_id);
        }
    }
}
