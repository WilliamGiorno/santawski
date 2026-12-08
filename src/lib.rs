//! Santawski: a Secret Santa draw as a Cloudflare Worker.
//!
//! One Worker serves everything under `/santawski`:
//! - `POST /santawski/api/draw`  runs the draw and emails every giver
//! - `GET  /santawski/api/gift?t=<token>`  returns the gift behind a signed link
//! - anything else is a static file from `public/`

pub mod draw;
pub mod link;
pub mod mail;
pub mod model;

use futures_util::future::join_all;
use serde_json::json;
use worker::email::{EmailAddress, SendEmailBuilder};
use worker::*;

const PREFIX: &str = "/santawski";

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let path = url.path();

    // shortcut: the domain root points here until williamgiorno.dev has a home page
    if path == "/" || path == PREFIX {
        return Response::redirect_with_status(url.join(&format!("{PREFIX}/"))?, 302);
    }
    let Some(path) = path.strip_prefix(PREFIX) else {
        return error(404, "Not found");
    };

    match (req.method(), path) {
        (Method::Post, "/api/draw") => handle_draw(req, &env).await,
        (Method::Get, "/api/gift") => handle_gift(&url, &env),
        (_, p) if p.starts_with("/api/") => error(405, "Method not allowed"),
        _ => serve_asset(&url, path, &env).await,
    }
}

async fn handle_draw(mut req: Request, env: &Env) -> Result<Response> {
    // Every draw sends emails from our domain, so cap it per client IP.
    let ip = req.headers().get("cf-connecting-ip")?.unwrap_or_else(|| "local".into());
    if !env.rate_limiter("LIMITER")?.limit(ip).await?.success {
        return error(429, "Too many draws, try again in a minute");
    }

    let Ok(body) = req.json::<model::DrawRequest>().await else {
        return error(400, "Invalid request body");
    };
    let request = match body.validate() {
        Ok(r) => r,
        Err(message) => return error(400, &message),
    };

    let site = env.var("SITE_URL")?.to_string();
    let sender = env.var("SENDER_EMAIL")?.to_string();
    let secret = env.secret("LINK_SECRET")?.to_string();
    let categories = categories(request.lang)?;

    let assignments = draw::draw(&request.players, &categories, random_below);
    let emailer = env.send_email("EMAIL")?;

    // Send all emails at once: one at a time, a 50-player draw would take many seconds.
    let sends = assignments.iter().map(|a| {
        let gift = link::Gift {
            giver: a.giver.name.clone(),
            receiver: a.receiver.name.clone(),
            category: a.category.clone(),
            budget: request.budget.clone(),
        };
        let gift_url = format!("{site}/gift/?t={}", link::sign(&gift, secret.as_bytes()));
        let m = mail::compose(
            request.lang,
            &site,
            &a.giver.name,
            request.organizer(),
            &request.budget,
            &gift_url,
        );
        let message = SendEmailBuilder::new_with_email_address_and_str(
            &EmailAddress::new("Santawski", &sender),
            &a.giver.email,
            &m.subject,
        );
        message.set_html(&m.html);
        message.set_text(&m.text);
        let emailer = &emailer;
        async move {
            let result = emailer.send_with_builder(&message).await;
            result.err().map(|e| {
                console_error!("email to {} failed: {:?}", a.giver.email, e);
                a.giver.email.clone()
            })
        }
    });
    let failed: Vec<String> = join_all(sends).await.into_iter().flatten().collect();

    if failed.is_empty() {
        Response::from_json(&json!({ "sent": assignments.len() }))
    } else {
        Ok(Response::from_json(&json!({ "error": "Some emails were not sent", "failed": failed }))?.with_status(502))
    }
}

fn handle_gift(url: &Url, env: &Env) -> Result<Response> {
    let token = url
        .query_pairs()
        .find(|(k, _)| k == "t")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    match link::verify(&token, env.secret("LINK_SECRET")?.to_string().as_bytes()) {
        Some(gift) => Response::from_json(&gift),
        None => error(400, "This link is not valid"),
    }
}

/// Static files live at the root of `public/`, so drop the prefix before asking
/// the assets binding, and put it back on the redirects it returns
/// (e.g. `/index.html` -> `/`).
async fn serve_asset(url: &Url, path: &str, env: &Env) -> Result<Response> {
    // Pages use relative links (`../api/draw`), so a folder must end with `/`.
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

/// Gift categories in the draw's language, embedded in the binary at build time.
fn categories(lang: model::Lang) -> Result<Vec<String>> {
    let mut all: std::collections::HashMap<String, Vec<String>> =
        serde_json::from_str(include_str!("categories.json")).map_err(|e| Error::RustError(e.to_string()))?;
    all.remove(lang.code())
        .ok_or_else(|| Error::RustError(format!("no categories for {}", lang.code())))
}

fn error(status: u16, message: &str) -> Result<Response> {
    Ok(Response::from_json(&json!({ "error": message }))?.with_status(status))
}

/// Uniform random integer in `0..n` from the platform's secure generator.
fn random_below(n: usize) -> usize {
    let mut bytes = [0u8; 8];
    getrandom::getrandom(&mut bytes).expect("crypto.getRandomValues is always available in Workers");
    // shortcut: modulo bias is ~n/2^64, irrelevant for a few dozen players
    (u64::from_le_bytes(bytes) % n as u64) as usize
}
