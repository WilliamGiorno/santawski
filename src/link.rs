//! Signed gift links.
//!
//! The link in each email carries the gift details as a token:
//! `base64url(json) + "." + base64url(hmac_sha256(secret, json))`.
//! The page sends the token back to the Worker, which shows the details only
//! if the signature matches. Nobody can forge or edit a link without the
//! secret, and no database is needed. The token is signed, not encrypted:
//! whoever holds a link can read its own details, which is the point.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    pub giver: String,
    pub receiver: String,
    pub category: String,
    pub budget: String,
}

pub fn sign(gift: &Gift, secret: &[u8]) -> String {
    let payload = serde_json::to_vec(gift).expect("Gift always serializes");
    let mut mac = HmacSha256::new_from_slice(secret).expect("HMAC accepts any key length");
    mac.update(&payload);
    format!("{}.{}", B64.encode(&payload), B64.encode(mac.finalize().into_bytes()))
}

/// Returns the gift only if the token was signed with `secret`.
pub fn verify(token: &str, secret: &[u8]) -> Option<Gift> {
    let (payload, signature) = token.split_once('.')?;
    let payload = B64.decode(payload).ok()?;
    let signature = B64.decode(signature).ok()?;
    let mut mac = HmacSha256::new_from_slice(secret).ok()?;
    mac.update(&payload);
    // verify_slice compares in constant time, so timing leaks nothing
    mac.verify_slice(&signature).ok()?;
    serde_json::from_slice(&payload).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"test-secret";

    fn gift() -> Gift {
        Gift {
            giver: "Anna".into(),
            receiver: "Bruno".into(),
            category: "Handmade".into(),
            budget: "20€".into(),
        }
    }

    #[test]
    fn a_signed_token_verifies() {
        assert_eq!(verify(&sign(&gift(), SECRET), SECRET), Some(gift()));
    }

    #[test]
    fn another_secret_is_rejected() {
        assert_eq!(verify(&sign(&gift(), SECRET), b"other"), None);
    }

    #[test]
    fn an_edited_payload_is_rejected() {
        let token = sign(&gift(), SECRET);
        let (_, signature) = token.split_once('.').unwrap();
        let mut forged = gift();
        forged.receiver = "Carla".into();
        let forged_payload = B64.encode(serde_json::to_vec(&forged).unwrap());
        assert_eq!(verify(&format!("{forged_payload}.{signature}"), SECRET), None);
    }

    #[test]
    fn garbage_is_rejected() {
        for t in ["", ".", "abc", "abc.def", "!!.!!"] {
            assert_eq!(verify(t, SECRET), None, "{t}");
        }
    }
}
