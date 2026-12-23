use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;

use platform_core::error::AppError;
use flate2::Compression;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};


pub(crate) type SebSettings = BTreeMap<String, SebValue>;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SebValue {
    String(String),
    Integer(i64),
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "SEB plist value model supports reals, arrays, and nested dicts"
        )
    )]
    Real(f64),
    Bool(bool),
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "SEB plist value model supports reals, arrays, and nested dicts"
        )
    )]
    Array(Vec<SebValue>),
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "SEB plist value model supports reals, arrays, and nested dicts"
        )
    )]
    Dict(SebSettings),
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

pub(crate) fn build_seb_settings(start_url: &str, quit_password: Option<&str>) -> SebSettings {
    let mut settings = SebSettings::new();
    settings.insert(
        "startURL".to_owned(),
        SebValue::String(start_url.to_owned()),
    );
    settings.insert("sendBrowserExamKey".to_owned(), SebValue::Bool(true));
    settings.insert("configPurpose".to_owned(), SebValue::Integer(0));
    settings.insert("allowQuit".to_owned(), SebValue::Bool(true));
    settings.insert("allowSpellCheck".to_owned(), SebValue::Bool(false));
    settings.insert("allowDictionaryLookup".to_owned(), SebValue::Bool(false));
    settings.insert("browserWindowAllowReload".to_owned(), SebValue::Bool(true));
    settings.insert("enablePrivateClipboard".to_owned(), SebValue::Bool(true));
    settings.insert(
        "examSessionClearCookiesOnStart".to_owned(),
        SebValue::Bool(false),
    );
    if let Some(password) = quit_password
        && !password.is_empty()
    {
        settings.insert(
            "hashedQuitPassword".to_owned(),
            SebValue::String(sha256_hex(password.as_bytes())),
        );
    }
    settings
}

fn json_value(value: &SebValue) -> String {
    match value {
        SebValue::Array(items) => {
            let parts: Vec<String> = items.iter().map(json_value).collect();
            format!("[{}]", parts.join(","))
        }
        SebValue::Dict(map) => json_dictionary(map),
        SebValue::String(text) => format!("\"{}\"", text.replace('"', "\\\"")),
        SebValue::Integer(num) => num.to_string(),
        SebValue::Real(num) => num.to_string(),
        SebValue::Bool(flag) => flag.to_string(),
    }
}

fn json_dictionary(settings: &SebSettings) -> String {
    let entries: Vec<String> = settings
        .iter()
        .filter(|(key, _)| key.as_str() != "originatorVersion")
        .filter(|(_, val)| !matches!(val, SebValue::Dict(dict) if dict.is_empty()))
        .map(|(key, val)| format!("\"{key}\":{}", json_value(val)))
        .collect();
    format!("{{{}}}", entries.join(","))
}

pub(crate) fn seb_json(settings: &SebSettings) -> String {
    json_dictionary(settings)
}

pub(crate) fn seb_config_key(settings: &SebSettings) -> String {
    sha256_hex(seb_json(settings).as_bytes())
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn plist_value(value: &SebValue) -> String {
    match value {
        SebValue::Array(items) => {
            let parts: Vec<String> = items.iter().map(plist_value).collect();
            format!("<array>{}</array>", parts.join(""))
        }
        SebValue::Dict(map) => plist_dictionary(map),
        SebValue::Bool(true) => "<true/>".to_owned(),
        SebValue::Bool(false) => "<false/>".to_owned(),
        SebValue::Integer(num) => format!("<integer>{num}</integer>"),
        SebValue::Real(num) => format!("<real>{num}</real>"),
        SebValue::String(text) => format!("<string>{}</string>", escape_xml(text)),
    }
}

fn plist_dictionary(settings: &SebSettings) -> String {
    let entries: Vec<String> = settings
        .iter()
        .map(|(key, val)| format!("<key>{}</key>{}", escape_xml(key), plist_value(val)))
        .collect();
    format!("<dict>{}</dict>", entries.join(""))
}

pub(crate) fn seb_plist(settings: &SebSettings) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">{}</plist>\n",
        plist_dictionary(settings)
    )
}

fn gzip_bytes(data: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(data)
        .map_err(|err| AppError::internal(format!("seb gzip write failed: {err}")))?;
    encoder
        .finish()
        .map_err(|err| AppError::internal(format!("seb gzip finish failed: {err}")))
}

pub(crate) fn seb_file(settings: &SebSettings) -> Result<Vec<u8>, AppError> {
    let inner = gzip_bytes(seb_plist(settings).as_bytes())?;
    let mut payload = Vec::with_capacity(4 + inner.len());
    payload.extend_from_slice(b"plnd");
    payload.extend_from_slice(&inner);
    gzip_bytes(&payload)
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use flate2::read::GzDecoder;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn seb_json_sorts_keys_excludes_originator_and_empty_dicts_and_keeps_slashes() {
        let mut nested = SebSettings::new();
        nested.insert("b".to_owned(), SebValue::String("x".to_owned()));
        nested.insert("a".to_owned(), SebValue::Bool(false));

        let mut list_item = SebSettings::new();
        list_item.insert("y".to_owned(), SebValue::Integer(1));
        list_item.insert("x".to_owned(), SebValue::Integer(2));

        let mut settings = SebSettings::new();
        settings.insert("zoom".to_owned(), SebValue::Real(1.5));
        settings.insert("allowQuit".to_owned(), SebValue::Bool(true));
        settings.insert("nested".to_owned(), SebValue::Dict(nested));
        settings.insert(
            "list".to_owned(),
            SebValue::Array(vec![SebValue::Dict(list_item)]),
        );
        assert_eq!(
            seb_json(&settings),
            r#"{"allowQuit":true,"list":[{"x":2,"y":1}],"nested":{"a":false,"b":"x"},"zoom":1.5}"#
        );
        assert!(seb_plist(&settings).contains("<key>zoom</key><real>1.5</real>"));

        let mut filtered = SebSettings::new();
        filtered.insert(
            "originatorVersion".to_owned(),
            SebValue::String("SEB_3".to_owned()),
        );
        filtered.insert("empty".to_owned(), SebValue::Dict(SebSettings::new()));
        filtered.insert("items".to_owned(), SebValue::Array(Vec::new()));
        filtered.insert("a".to_owned(), SebValue::Integer(1));
        assert_eq!(seb_json(&filtered), r#"{"a":1,"items":[]}"#);

        let mut url_map = SebSettings::new();
        url_map.insert(
            "startURL".to_owned(),
            SebValue::String("https://exam.example/my-exams".to_owned()),
        );
        assert_eq!(
            seb_json(&url_map),
            r#"{"startURL":"https://exam.example/my-exams"}"#
        );
    }

    #[test]
    fn seb_config_key_matches_legacy_vectors_with_and_without_quit_password() {
        let base = build_seb_settings("https://exam.example/my-exams", None);
        assert!(!base.contains_key("hashedQuitPassword"));
        assert_eq!(
            seb_config_key(&base),
            "9b81ec764554e35eb639defb822465a44e975832d1a01b6590a4e3ce6ffb52bb"
        );

        let with_pw = build_seb_settings("https://exam.example/my-exams", Some("rahasia123"));
        assert_eq!(
            with_pw.get("hashedQuitPassword"),
            Some(&SebValue::String(
                "bee5688aea66a47460b19c76f8f199c6b9585eb726f8322b1429793863609ca2".to_owned()
            ))
        );
        assert!(!seb_json(&with_pw).contains("rahasia123"));
        assert!(!seb_plist(&with_pw).contains("rahasia123"));
        assert_eq!(
            seb_config_key(&with_pw),
            "412c9e5caeac63b7c3a27bb4373c9d1077d0bb22dd2c8495e360d380a3b0d047"
        );
    }

    #[test]
    fn seb_file_round_trips_double_gzip_plnd_and_xml_escaped_plist() -> TestResult {
        let settings = build_seb_settings("https://exam.example/my-exams?x=1&y=<2>", None);
        let raw = seb_file(&settings)?;

        let mut outer = Vec::new();
        GzDecoder::new(raw.as_slice()).read_to_end(&mut outer)?;
        assert!(outer.starts_with(b"plnd"));

        let mut xml = String::new();
        GzDecoder::new(&outer[4..]).read_to_string(&mut xml)?;
        assert_eq!(xml, seb_plist(&settings));
        assert!(xml.contains(
            "<key>startURL</key><string>https://exam.example/my-exams?x=1&amp;y=&lt;2&gt;</string>"
        ));
        assert!(xml.contains("<key>sendBrowserExamKey</key><true/>"));
        assert!(xml.contains("<key>configPurpose</key><integer>0</integer>"));
        Ok(())
    }
}
