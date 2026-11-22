use std::ffi::OsString;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
}

impl Language {
    pub fn from_args(args: &[OsString]) -> Self {
        let mut language = Self::De;
        let mut args = args.iter().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--" {
                break;
            }
            if arg == "--language" {
                if let Some(value) = args.next() {
                    language = if value == "en" { Self::En } else { Self::De };
                }
            } else if arg == "--language=en" {
                language = Self::En;
            } else if arg == "--language=de" {
                language = Self::De;
            }
        }
        language
    }
}

pub fn text(language: Language, de: &'static str, en: &'static str) -> &'static str {
    match language {
        Language::De => de,
        Language::En => en,
    }
}

pub fn safe(value: &str) -> String {
    value
        .chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}
