//! Santawski: a Secret Santa draw as a Cloudflare Worker.
//!
//! One Worker serves everything under `/santawski`:
//! - `POST /santawski/api/rooms`                create a room; answers its code and the organizer's token
//! - `GET  /santawski/api/rooms/:code`          what the caller may see (`Authorization: Bearer <token>`)
//! - `POST /santawski/api/rooms/:code/{join,remove,draw}`
//! - `GET  /santawski/api/gift?t=<token>`       the gift behind a signed link (the links sent by email before)
//! - anything else is a static file from `public/`
//!
//! Each room is a Durable Object (`object.rs`); its rules are in `room.rs`.

pub mod draw;
pub mod link;
pub mod model;
pub mod object;
pub mod room;

pub use object::RoomObject;

use serde_json::json;
use worker::*;

const PREFIX: &str = "/santawski";
const MAX_BODY: usize = 1024;
const TRIES_CODE: usize = 5;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let path = url.path();

    // shortcut: the domain root points here until williamgiorno.dev has a home page
    if path == "/" || path == PREFIX {
        return Response::redirect_with_status(url.join(&format!("{PREFIX}/"))?, 302);
    }
    let Some(path) = path.strip_prefix(PREFIX) else {
        return error(404, "not_found");
    };
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();

    match (req.method(), parts.as_slice()) {
        (Method::Post, ["api", "rooms"]) => create_room(req, &env).await,
        (Method::Get, ["api", "rooms", code]) => room_call(req, &env, code, "state").await,
        (Method::Post, ["api", "rooms", code, action]) if matches!(*action, "join" | "remove" | "draw") => {
            room_call(req, &env, code, action).await
        }
        (Method::Get, ["api", "gift"]) => handle_gift(&url, &env),
        _ if parts.first() == Some(&"api") => error(404, "not_found"),
        _ => serve_asset(&url, path, &env).await,
    }
}

/// `POST /api/rooms`: the object refuses a code already in use, so try another one.
async fn create_room(mut req: Request, env: &Env) -> Result<Response> {
    if !is_json(&req)? {
        return error(415, "unsupported_type");
    }
    if limited(env, "CREATE_LIMITER", &req).await? {
        return error(429, "rate_limited");
    }
    let body = req.text().await?;
    if body.len() > MAX_BODY {
        return error(413, "too_large");
    }
    for _ in 0..TRIES_CODE {
        let res = to_room(env, &room::new_code(), "create", Method::Post, None, &body).await?;
        if res.status_code() != 409 {
            return Ok(res);
        }
    }
    error(503, "no_code")
}

/// State, join, remove and draw: the room decides; this checks the shape and the limits.
async fn room_call(mut req: Request, env: &Env, code: &str, action: &str) -> Result<Response> {
    if !room::is_code(code) {
        return error(404, "not_found");
    }
    if matches!(req.method(), Method::Post) && !is_json(&req)? {
        return error(415, "unsupported_type");
    }
    // slows down guessing codes: a join is the only way in without a token
    if action == "join" && limited(env, "JOIN_LIMITER", &req).await? {
        return error(429, "rate_limited");
    }
    let auth = req.headers().get("authorization")?;
    let body = req.text().await?;
    if body.len() > MAX_BODY {
        return error(413, "too_large");
    }
    to_room(env, code, action, req.method(), auth, &body).await
}

/// Hands the request to the room's object as `/<code>/<action>`, keeping the auth header and the body.
async fn to_room(
    env: &Env,
    code: &str,
    action: &str,
    method: Method,
    auth: Option<String>,
    body: &str,
) -> Result<Response> {
    let headers = Headers::new();
    if let Some(auth) = auth {
        headers.set("authorization", &auth)?;
    }
    let mut init = RequestInit::new();
    init.with_method(method).with_headers(headers);
    if !body.is_empty() {
        init.with_body(Some(worker::wasm_bindgen::JsValue::from_str(body)));
    }
    let req = Request::new_with_init(&format!("https://room/{code}/{action}"), &init)?;
    let stub = env.durable_object("ROOM")?.id_from_name(code)?.get_stub()?;
    stub.fetch_with_request(req).await
}

fn is_json(req: &Request) -> Result<bool> {
    Ok(req
        .headers()
        .get("content-type")?
        .unwrap_or_default()
        .starts_with("application/json"))
}

/// True when this client IP has used up the named limit.
async fn limited(env: &Env, name: &str, req: &Request) -> Result<bool> {
    let ip = req.headers().get("cf-connecting-ip")?.unwrap_or_else(|| "local".into());
    Ok(!env.rate_limiter(name)?.limit(ip).await?.success)
}

fn handle_gift(url: &Url, env: &Env) -> Result<Response> {
    let token = url
        .query_pairs()
        .find(|(k, _)| k == "t")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    match link::verify(&token, env.secret("LINK_SECRET")?.to_string().as_bytes()) {
        Some(gift) => Response::from_json(&gift),
        None => error(400, "invalid_link"),
    }
}

/// Static files live at the root of `public/`, so drop the prefix before asking
/// the assets binding, and put it back on the redirects it returns
/// (e.g. `/index.html` -> `/`).
async fn serve_asset(url: &Url, path: &str, env: &Env) -> Result<Response> {
    // Pages use relative links (`../api/rooms`), so a folder must end with `/`.
    // The assets binding serves `/create` as is, so redirect it here.
    let last = path.rsplit('/').next().unwrap_or_default();
    if !last.is_empty() && !last.contains('.') {
        let mut folder = url.clone();
        folder.set_path(&format!("{PREFIX}{path}/"));
        return Response::redirect_with_status(folder, 301);
    }
    let mut asset_url = url.clone();
    asset_url.set_path(path);
    let res = env.assets("ASSETS")?.fetch(asset_url.to_string(), None).await?;
    if let Some(location) = res.headers().get("location")?
        && location.starts_with('/')
    {
        return Response::redirect_with_status(url.join(&format!("{PREFIX}{location}"))?, res.status_code());
    }
    Ok(res)
}

/// Gift categories in the room's language, embedded in the binary at build time.
fn categories(lang: model::Lang) -> Result<Vec<String>> {
    let mut all: std::collections::HashMap<String, Vec<String>> =
        serde_json::from_str(include_str!("categories.json")).map_err(|e| Error::RustError(e.to_string()))?;
    all.remove(lang.code())
        .ok_or_else(|| Error::RustError(format!("no categories for {}", lang.code())))
}

fn error(status: u16, code: &str) -> Result<Response> {
    Ok(Response::from_json(&json!({ "error": code }))?.with_status(status))
}
