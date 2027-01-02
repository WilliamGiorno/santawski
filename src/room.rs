//! The rules of a room: who may do what, and what each person may see.
//! No storage and no Worker types here, so `cargo test` checks it all. The
//! Durable Object (`object.rs`) loads a `Room`, calls one method and saves it.

use crate::{draw, link, model::Lang};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use serde::{Deserialize, Serialize};

pub const MIN_PLAYERS: usize = 3;
pub const MAX_PLAYERS: usize = 50;
const MAX_NAME_LEN: usize = 60;
const MAX_BUDGET_LEN: usize = 20;
/// No 0, 1, I or O: easy to read aloud. 32 symbols, so a byte mod 32 has no bias.
pub const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const CODE_LEN: usize = 8;

/// Why a request is refused. `code` is what the page translates; it is never shown as is.
#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    NotFound,
    NotMember,
    NotHost,
    Invalid,
    NameEmpty,
    NameLong,
    NameInvalid,
    NameTaken,
    BudgetInvalid,
    Started,
    Full,
    TooFew,
    Exists,
    Internal(String),
}

impl Fail {
    pub fn status(&self) -> u16 {
        match self {
            Fail::NotFound => 404,
            Fail::NotMember | Fail::NotHost => 403,
            Fail::Invalid
            | Fail::NameEmpty
            | Fail::NameLong
            | Fail::NameInvalid
            | Fail::BudgetInvalid
            | Fail::TooFew => 400,
            Fail::NameTaken | Fail::Started | Fail::Full | Fail::Exists => 409,
            Fail::Internal(_) => 500,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Fail::NotFound => "not_found",
            Fail::NotMember => "not_member",
            Fail::NotHost => "not_host",
            Fail::Invalid => "invalid",
            Fail::NameEmpty => "name_empty",
            Fail::NameLong => "name_long",
            Fail::NameInvalid => "name_invalid",
            Fail::NameTaken => "name_taken",
            Fail::BudgetInvalid => "budget_invalid",
            Fail::Started => "room_started",
            Fail::Full => "room_full",
            Fail::TooFew => "too_few",
            Fail::Exists => "exists",
            Fail::Internal(_) => "internal",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Seat {
    pub uid: String,
    pub name: String,
    pub token: String,
}

/// One room. `host` is the organizer's uid; `assignments` is set once, by the draw.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    host: String,
    lang: Lang,
    budget: String,
    seats: Vec<Seat>,
    assignments: Option<Vec<draw::Assignment<String>>>,
}

/// What one person sees. `gift` is their signed link once the draw happened; nobody else's is included.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub drawn: bool,
    pub budget: String,
    pub am_host: bool,
    pub players: Vec<PlayerView>,
    pub gift: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerView {
    pub uid: String,
    pub name: String,
    pub host: bool,
}

impl Room {
    /// A new room with the organizer as its only player.
    pub fn create(name: &str, budget: &str, lang: Lang, uid: String, token: String) -> Result<Room, Fail> {
        let name = clean_name(name)?;
        let budget = clean_budget(budget)?;
        Ok(Room {
            host: uid.clone(),
            lang,
            budget,
            seats: vec![Seat { uid, name, token }],
            assignments: None,
        })
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn host_token(&self) -> &str {
        &self.seats[0].token
    }

    /// Enters the room, or gives back the token of someone already in it (a reload or a new device).
    /// `uid` and `new_token` are used only if the person is new.
    pub fn join(&mut self, name: &str, token: Option<&str>, uid: String, new_token: String) -> Result<String, Fail> {
        if let Some(seat) = token.and_then(|t| self.seat(Some(t)).ok()) {
            return Ok(seat.token.clone());
        }
        if self.assignments.is_some() {
            return Err(Fail::Started);
        }
        if self.seats.len() >= MAX_PLAYERS {
            return Err(Fail::Full);
        }
        let name = clean_name(name)?;
        if self.seats.iter().any(|s| s.name.to_lowercase() == name.to_lowercase()) {
            return Err(Fail::NameTaken);
        }
        self.seats.push(Seat {
            uid,
            name,
            token: new_token.clone(),
        });
        Ok(new_token)
    }

    /// The organizer takes someone out, before the draw. The organizer cannot remove themselves.
    pub fn remove(&mut self, token: Option<&str>, uid: &str) -> Result<(), Fail> {
        let me = self.seat(token)?.uid.clone();
        if me != self.host {
            return Err(Fail::NotHost);
        }
        if self.assignments.is_some() {
            return Err(Fail::Started);
        }
        if uid == self.host {
            return Err(Fail::Invalid);
        }
        let before = self.seats.len();
        self.seats.retain(|s| s.uid != uid);
        if self.seats.len() == before {
            return Err(Fail::Invalid);
        }
        Ok(())
    }

    /// The organizer draws, once. A second press changes nothing.
    pub fn draw(
        &mut self,
        token: Option<&str>,
        categories: &[String],
        rand: impl FnMut(usize) -> usize,
    ) -> Result<(), Fail> {
        let me = self.seat(token)?.uid.clone();
        if me != self.host {
            return Err(Fail::NotHost);
        }
        if self.assignments.is_some() {
            return Ok(());
        }
        if self.seats.len() < MIN_PLAYERS {
            return Err(Fail::TooFew);
        }
        let uids: Vec<String> = self.seats.iter().map(|s| s.uid.clone()).collect();
        self.assignments = Some(draw::draw(&uids, categories, rand));
        Ok(())
    }

    /// Everything the person with `token` may see. `sign` turns their own gift into a signed token.
    pub fn view(&self, token: Option<&str>, sign: impl Fn(&link::Gift) -> String) -> Result<View, Fail> {
        let me = self.seat(token)?;
        let gift = self
            .assignments
            .as_ref()
            .and_then(|list| list.iter().find(|a| a.giver == me.uid))
            .map(|a| {
                sign(&link::Gift {
                    giver: me.name.clone(),
                    receiver: self.name_of(&a.receiver),
                    category: a.category.clone(),
                    budget: self.budget.clone(),
                })
            });
        Ok(View {
            drawn: self.assignments.is_some(),
            budget: self.budget.clone(),
            am_host: me.uid == self.host,
            players: self
                .seats
                .iter()
                .map(|s| PlayerView {
                    uid: s.uid.clone(),
                    name: s.name.clone(),
                    host: s.uid == self.host,
                })
                .collect(),
            gift,
        })
    }

    fn seat(&self, token: Option<&str>) -> Result<&Seat, Fail> {
        let token = token.ok_or(Fail::NotMember)?;
        self.seats
            .iter()
            .find(|s| same_text(&s.token, token))
            .ok_or(Fail::NotMember)
    }

    fn name_of(&self, uid: &str) -> String {
        self.seats
            .iter()
            .find(|s| s.uid == uid)
            .map(|s| s.name.clone())
            .unwrap_or_default()
    }
}

/// Trims, squeezes the spaces, and checks length and characters. Returns the name to store.
pub fn clean_name(raw: &str) -> Result<String, Fail> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(Fail::NameEmpty);
    }
    if name.chars().count() > MAX_NAME_LEN {
        return Err(Fail::NameLong);
    }
    if name.chars().any(char::is_control) {
        return Err(Fail::NameInvalid);
    }
    Ok(name)
}

fn clean_budget(raw: &str) -> Result<String, Fail> {
    let budget = raw.trim();
    if budget.chars().count() > MAX_BUDGET_LEN || budget.chars().any(char::is_control) {
        return Err(Fail::BudgetInvalid);
    }
    Ok(budget.to_string())
}

/// True for a code shaped like the ones `new_code` makes.
pub fn is_code(code: &str) -> bool {
    code.len() == CODE_LEN && code.bytes().all(|b| CODE_ALPHABET.contains(&b))
}

/// Compares without stopping at the first difference, so the time does not reveal the token.
fn same_text(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn new_code() -> String {
    random_bytes::<CODE_LEN>()
        .iter()
        .map(|b| CODE_ALPHABET[*b as usize % CODE_ALPHABET.len()] as char)
        .collect()
}

/// Secret that identifies one person in one room: 32 random bytes, base64url.
pub fn new_token() -> String {
    B64.encode(random_bytes::<24>())
}

pub fn new_uid() -> String {
    B64.encode(random_bytes::<6>())
}

/// Uniform integer in `0..n` from the platform's secure generator.
pub fn random_below(n: usize) -> usize {
    // shortcut: modulo bias is ~n/2^64, irrelevant for a few dozen players
    (u64::from_le_bytes(random_bytes::<8>()) % n as u64) as usize
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    getrandom::getrandom(&mut bytes).expect("crypto.getRandomValues is always available in Workers");
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cats() -> Vec<String> {
        vec!["Handmade".into(), "Eco".into(), "Cute".into()]
    }

    /// Host `u0` plus `others` more people, with uids `u1…` and tokens `t1…`.
    fn room_with(others: usize) -> Room {
        let mut r = Room::create("Anna", "20€", Lang::En, "u0".into(), "t0".into()).unwrap();
        for i in 1..=others {
            r.join(&format!("P{i}"), None, format!("u{i}"), format!("t{i}"))
                .unwrap();
        }
        r
    }

    fn sign(g: &link::Gift) -> String {
        format!("{}>{}:{}", g.giver, g.receiver, g.category)
    }

    #[test]
    fn names_are_trimmed_squeezed_and_checked() {
        assert_eq!(clean_name("  Mo   Li ").unwrap(), "Mo Li");
        assert_eq!(clean_name("A").unwrap(), "A");
        assert_eq!(clean_name(" \t ").unwrap_err(), Fail::NameEmpty);
        assert_eq!(clean_name(&"x".repeat(61)).unwrap_err(), Fail::NameLong);
        assert!(clean_name(&"x".repeat(60)).is_ok());
        assert_eq!(clean_name("Da\u{7}ve").unwrap_err(), Fail::NameInvalid);
    }

    #[test]
    fn the_budget_is_limited_and_clean() {
        assert_eq!(
            Room::create("A", " 20€ ", Lang::En, "u".into(), "t".into())
                .unwrap()
                .budget,
            "20€"
        );
        assert_eq!(
            Room::create("A", &"9".repeat(21), Lang::En, "u".into(), "t".into()).unwrap_err(),
            Fail::BudgetInvalid
        );
        assert_eq!(
            Room::create("A", "20\n€", Lang::En, "u".into(), "t".into()).unwrap_err(),
            Fail::BudgetInvalid
        );
    }

    #[test]
    fn names_cannot_repeat_ignoring_case() {
        let mut r = room_with(0);
        assert_eq!(
            r.join("anna", None, "u1".into(), "t1".into()).unwrap_err(),
            Fail::NameTaken
        );
        assert!(r.join("Bo", None, "u1".into(), "t1".into()).is_ok());
    }

    #[test]
    fn rejoining_with_your_token_gives_the_same_seat() {
        let mut r = room_with(1);
        assert_eq!(r.join("Whatever", Some("t1"), "uX".into(), "tX".into()).unwrap(), "t1");
        assert_eq!(r.seats.len(), 2);
    }

    #[test]
    fn a_room_holds_fifty_people_and_then_it_is_full() {
        let mut r = room_with(MAX_PLAYERS - 1);
        assert_eq!(r.join("Last", None, "uL".into(), "tL".into()).unwrap_err(), Fail::Full);
    }

    #[test]
    fn nobody_enters_or_leaves_after_the_draw() {
        let mut r = room_with(3);
        r.draw(Some("t0"), &cats(), |_| 0).unwrap();
        assert_eq!(
            r.join("New", None, "uN".into(), "tN".into()).unwrap_err(),
            Fail::Started
        );
        assert_eq!(r.remove(Some("t0"), "u1").unwrap_err(), Fail::Started);
        assert!(r.join("P1", Some("t1"), "x".into(), "y".into()).is_ok());
    }

    #[test]
    fn only_the_organizer_removes_and_never_themselves() {
        let mut r = room_with(3);
        assert_eq!(r.remove(Some("t1"), "u2").unwrap_err(), Fail::NotHost);
        assert_eq!(r.remove(None, "u2").unwrap_err(), Fail::NotMember);
        assert_eq!(r.remove(Some("t0"), "u0").unwrap_err(), Fail::Invalid);
        assert_eq!(r.remove(Some("t0"), "nobody").unwrap_err(), Fail::Invalid);
        r.remove(Some("t0"), "u2").unwrap();
        assert_eq!(r.seats.len(), 3);
    }

    #[test]
    fn the_draw_needs_three_people_and_happens_once() {
        let mut r = room_with(1);
        assert_eq!(r.draw(Some("t0"), &cats(), |_| 0).unwrap_err(), Fail::TooFew);
        r.join("P9", None, "u9".into(), "t9".into()).unwrap();
        assert_eq!(r.draw(Some("t1"), &cats(), |_| 0).unwrap_err(), Fail::NotHost);
        r.draw(Some("t0"), &cats(), |_| 0).unwrap();
        let first = format!("{:?}", r.assignments);
        r.draw(Some("t0"), &cats(), |n| n - 1).unwrap();
        assert_eq!(format!("{:?}", r.assignments), first);
    }

    #[test]
    fn each_person_sees_only_their_own_gift() {
        let mut r = room_with(2);
        assert_eq!(r.view(Some("t1"), sign).unwrap().gift, None);
        r.draw(Some("t0"), &cats(), |_| 0).unwrap();
        let mine = r.view(Some("t1"), sign).unwrap();
        let gift = mine.gift.clone().unwrap();
        assert!(gift.starts_with("P1>"), "{gift}");
        assert!(mine.drawn && !mine.am_host && mine.budget == "20€");
        let host = r.view(Some("t0"), sign).unwrap();
        assert!(host.am_host && host.gift.is_some() && host.gift != mine.gift);
        assert_eq!(host.players.iter().filter(|p| p.host).count(), 1);
    }

    #[test]
    fn a_wrong_or_missing_token_is_not_a_member() {
        let r = room_with(1);
        assert_eq!(r.view(None, sign).unwrap_err(), Fail::NotMember);
        assert_eq!(r.view(Some("t"), sign).unwrap_err(), Fail::NotMember);
        assert_eq!(r.view(Some("t00"), sign).unwrap_err(), Fail::NotMember);
    }

    #[test]
    fn codes_have_the_right_shape() {
        for _ in 0..50 {
            assert!(is_code(&new_code()));
        }
        assert!(!is_code("ABCDEFG"));
        assert!(!is_code("ABCDEF0O"));
    }
}
