//! Request bodies and the language they carry.

use serde::Deserialize;

/// Language of the room's gift categories, picked by the organizer's page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    It,
    // serde(other) has to sit on the last variant: unknown codes fall back to English
    #[default]
    #[serde(other)]
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::It => "it",
        }
    }
}

/// `POST /api/rooms`: the organizer's name and budget.
#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    pub name: String,
    #[serde(default)]
    pub budget: String,
    #[serde(default)]
    pub lang: Lang,
}

/// `POST /api/rooms/:code/join`: the name of whoever enters.
#[derive(Debug, Deserialize)]
pub struct JoinRequest {
    pub name: String,
}

/// `POST /api/rooms/:code/remove`: the person the organizer takes out.
#[derive(Debug, Deserialize)]
pub struct RemoveRequest {
    pub uid: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_languages_fall_back_to_english() {
        let r: CreateRequest = serde_json::from_str(r#"{"name": "A", "lang": "fr"}"#).unwrap();
        assert_eq!(r.lang, Lang::En);
        let r: CreateRequest = serde_json::from_str(r#"{"name": "A", "lang": "it"}"#).unwrap();
        assert_eq!(r.lang, Lang::It);
    }
}
