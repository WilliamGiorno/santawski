//! The Durable Object of one room. Its state sits in the object's own storage, and an
//! alarm deletes the room 30 days after it was created. Each request runs alone
//! (`block_concurrency_while`), so two presses of "draw" can never make two draws.

use crate::{
    categories, link, model,
    room::{self, Fail, Room},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::Duration;
use worker::*;

const KEY: &str = "room";
const LIFETIME: Duration = Duration::from_secs(30 * 24 * 60 * 60);

#[durable_object]
pub struct RoomObject {
    state: State,
    env: Env,
}

impl DurableObject for RoomObject {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// The path is `/<code>/<action>`, see `to_room` in lib.rs.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let url = req.url()?;
        let (code, action) = url.path().trim_matches('/').rsplit_once('/').unwrap_or(("", ""));
        let (code, action) = (code.to_string(), action.to_string());
        let token = req
            .headers()
            .get("authorization")?
            .and_then(|h| h.strip_prefix("Bearer ").map(str::to_string));
        let body = req.text().await?;
        let secret = self.env.secret("LINK_SECRET")?.to_string();
        let storage = self.state.storage();

        let outcome = self
            .state
            .block_concurrency_while(async move {
                Ok::<_, Error>(act(&storage, &secret, &code, &action, token.as_deref(), &body).await)
            })
            .await?;

        match outcome {
            Ok((status, value)) => Response::from_json(&value).map(|r| r.with_status(status)),
            Err(fail) => {
                if let Fail::Internal(message) = &fail {
                    console_error!("room failed: {message}");
                }
                Response::from_json(&json!({ "error": fail.code() })).map(|r| r.with_status(fail.status()))
            }
        }
    }

    async fn alarm(&self) -> Result<Response> {
        self.state.storage().delete_all().await?;
        Response::ok("room deleted")
    }
}

/// One request against the stored room. Returns the status and the JSON body.
async fn act(
    storage: &Storage,
    secret: &str,
    code: &str,
    action: &str,
    token: Option<&str>,
    body: &str,
) -> std::result::Result<(u16, Value), Fail> {
    if action == "create" {
        if storage.get::<Room>(KEY).await?.is_some() {
            return Err(Fail::Exists);
        }
        let input: model::CreateRequest = parse(body)?;
        let room = Room::create(
            &input.name,
            &input.budget,
            input.lang,
            room::new_uid(),
            room::new_token(),
        )?;
        storage.put(KEY, &room).await?;
        storage.set_alarm(LIFETIME).await?;
        return Ok((201, json!({ "code": code, "token": room.host_token() })));
    }

    let mut room: Room = storage.get(KEY).await?.ok_or(Fail::NotFound)?;
    match action {
        "state" => view(&room, token, secret),
        "join" => {
            let input: model::JoinRequest = parse(body)?;
            let mine = room.join(&input.name, token, room::new_uid(), room::new_token())?;
            storage.put(KEY, &room).await?;
            Ok((200, json!({ "token": mine })))
        }
        "remove" => {
            let input: model::RemoveRequest = parse(body)?;
            room.remove(token, &input.uid)?;
            storage.put(KEY, &room).await?;
            view(&room, token, secret)
        }
        "draw" => {
            let cats = categories(room.lang())?;
            room.draw(token, &cats, room::random_below)?;
            storage.put(KEY, &room).await?;
            view(&room, token, secret)
        }
        _ => Err(Fail::NotFound),
    }
}

fn view(room: &Room, token: Option<&str>, secret: &str) -> std::result::Result<(u16, Value), Fail> {
    let view = room.view(token, |gift: &link::Gift| link::sign(gift, secret.as_bytes()))?;
    Ok((200, json!(view)))
}

fn parse<T: DeserializeOwned>(body: &str) -> std::result::Result<T, Fail> {
    serde_json::from_str(body).map_err(|_| Fail::Invalid)
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Fail::Internal(e.to_string())
    }
}
