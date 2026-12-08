//! Request types and their validation.

use serde::Deserialize;

pub const MIN_PLAYERS: usize = 3;
pub const MAX_PLAYERS: usize = 50;
const MAX_NAME_LEN: usize = 60;
const MAX_EMAIL_LEN: usize = 254;
const MAX_BUDGET_LEN: usize = 20;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Player {
    pub name: String,
    pub email: String,
}

/// Language of the emails and categories, picked by the organizer's page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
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

/// Body of `POST /api/draw`. The first player is the organizer.
#[derive(Debug, Deserialize)]
pub struct DrawRequest {
    pub players: Vec<Player>,
    #[serde(default)]
    pub budget: String,
    #[serde(default)]
    pub lang: Lang,
}

impl DrawRequest {
    /// Trims every field and checks the rules a draw needs.
    /// Returns a message meant for the user when something is wrong.
    pub fn validate(mut self) -> Result<Self, String> {
        for p in &mut self.players {
            p.name = p.name.trim().to_string();
            p.email = p.email.trim().to_lowercase();
        }
        self.budget = self.budget.trim().to_string();

        if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&self.players.len()) {
            return Err(format!("A draw needs {MIN_PLAYERS} to {MAX_PLAYERS} players"));
        }
        for p in &self.players {
            // names end up in email subjects, where a line break would break the header
            if p.name.is_empty() || p.name.chars().count() > MAX_NAME_LEN || p.name.contains(char::is_control) {
                return Err(format!("Invalid name: \"{}\"", p.name));
            }
            if !is_email(&p.email) || p.email.len() > MAX_EMAIL_LEN {
                return Err(format!("Invalid email for {}", p.name));
            }
        }
        let mut emails: Vec<&str> = self.players.iter().map(|p| p.email.as_str()).collect();
        emails.sort_unstable();
        if emails.windows(2).any(|w| w[0] == w[1]) {
            return Err("The same email appears twice".into());
        }
        if self.budget.chars().count() > MAX_BUDGET_LEN || self.budget.contains(char::is_control) {
            return Err("Budget is too long".into());
        }
        Ok(self)
    }

    pub fn organizer(&self) -> &str {
        &self.players[0].name
    }
}

/// Loose check: one `@`, something before it, a dot in the domain, no spaces.
/// The real proof that an address works is the email arriving.
fn is_email(s: &str) -> bool {
    match s.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !s.contains(char::is_whitespace)
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(players: &[(&str, &str)], budget: &str) -> DrawRequest {
        DrawRequest {
            players: players
                .iter()
                .map(|(n, e)| Player {
                    name: n.to_string(),
                    email: e.to_string(),
                })
                .collect(),
            budget: budget.into(),
            lang: Lang::En,
        }
    }

    const OK: [(&str, &str); 3] = [("Anna", "anna@x.it"), ("Bruno", "bruno@x.it"), ("Carla", "carla@x.it")];

    #[test]
    fn accepts_a_valid_group_and_trims_it() {
        let r = req(&[(" Anna ", " ANNA@x.it"), OK[1], OK[2]], " 20€ ")
            .validate()
            .unwrap();
        assert_eq!(
            r.players[0],
            Player {
                name: "Anna".into(),
                email: "anna@x.it".into()
            }
        );
        assert_eq!(r.budget, "20€");
        assert_eq!(r.organizer(), "Anna");
    }

    #[test]
    fn rejects_too_few_players() {
        assert!(req(&OK[..2], "").validate().is_err());
    }

    #[test]
    fn rejects_bad_emails() {
        for bad in ["nope", "a@b", "@x.it", "a b@x.it", "a@x.it.", "a@@x.it"] {
            assert!(req(&[OK[0], OK[1], ("Dario", bad)], "").validate().is_err(), "{bad}");
        }
    }

    #[test]
    fn rejects_duplicate_emails_ignoring_case() {
        assert!(req(&[OK[0], OK[1], ("Dario", "ANNA@x.it")], "").validate().is_err());
    }

    #[test]
    fn unknown_languages_fall_back_to_english() {
        let r: DrawRequest = serde_json::from_str(r#"{"players": [], "lang": "fr"}"#).unwrap();
        assert_eq!(r.lang, Lang::En);
        let r: DrawRequest = serde_json::from_str(r#"{"players": [], "lang": "it"}"#).unwrap();
        assert_eq!(r.lang, Lang::It);
    }

    #[test]
    fn rejects_control_characters() {
        assert!(req(&[OK[0], OK[1], ("Da\r\nBcc: x", "d@x.it")], "").validate().is_err());
        assert!(req(&OK, "20\n€").validate().is_err());
    }

    #[test]
    fn rejects_empty_names() {
        assert!(req(&[OK[0], OK[1], ("  ", "d@x.it")], "").validate().is_err());
    }
}
