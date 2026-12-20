//! Product-owned account transport. Never forwards credentials through the normal
//! project-server transport, follows redirects, or accepts a caller-selected URL.

use serde_json::Value;

pub const ENDPOINT: &str = "https://fqcbfnktdvqojyezxeis.supabase.co/functions/v1/adigunelectplan-accounts";
const ORIGIN: &str = "https://adigunelectplan.hephzibahbehulah.com";
const LIMIT: usize = 16_384;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { InvalidRequest, Unavailable, InvalidResponse }

/// The server's status is retained so the account client can distinguish a rejected
/// code, rate limiting, and an unavailable service without inventing a session.
pub struct Reply { pub status: u16, pub body: Value }

fn request_bytes(body: &Value) -> Result<Vec<u8>, Error> {
    let fields = body.as_object().ok_or(Error::InvalidRequest)?;
    if fields.keys().any(|k| !matches!(k.as_str(), "step" | "mode" | "email" | "password" | "code" | "allowStart" | "installationId" | "tickets")) {
        return Err(Error::InvalidRequest);
    }
    if !matches!(fields.get("step").and_then(Value::as_str), Some("begin" | "verify" | "guest" | "sign-out")) {
        return Err(Error::InvalidRequest);
    }
    let bytes = serde_json::to_vec(body).map_err(|_| Error::InvalidRequest)?;
    if bytes.len() > LIMIT { return Err(Error::InvalidRequest); }
    Ok(bytes)
}

#[derive(Clone, Copy)]
enum Route { Account, Workspace }

impl Route {
    fn endpoint(self) -> &'static str {
        match self {
            Self::Account => ENDPOINT,
            Self::Workspace => "https://fqcbfnktdvqojyezxeis.supabase.co/functions/v1/adigunelectplan-accounts/workspace",
        }
    }

    fn limit(self) -> usize {
        match self { Self::Account => LIMIT, Self::Workspace => LIMIT + 2_097_152 }
    }
}

#[cfg(test)]
fn reply(status: u16, bytes: &[u8]) -> Result<Reply, Error> {
    parse_reply(Route::Account, status, bytes)
}

fn parse_reply(route: Route, status: u16, bytes: &[u8]) -> Result<Reply, Error> {
    let extra = matches!(route, Route::Workspace) && matches!(status, 404 | 413);
    if bytes.len() > route.limit() || !(extra || matches!(status, 200 | 400 | 401 | 403 | 409 | 415 | 429 | 503)) {
        return Err(Error::InvalidResponse);
    }
    let body: Value = serde_json::from_slice(bytes).map_err(|_| Error::InvalidResponse)?;
    let fields = body.as_object().ok_or(Error::InvalidResponse)?;
    // Provider credentials never belong in the native client protocol.
    if fields.keys().any(|k| matches!(k.as_str(), "access_token" | "refresh_token" | "session" | "providerToken")) {
        return Err(Error::InvalidResponse);
    }
    Ok(Reply { status, body })
}

/// Sends one explicit account action. Calling this never starts a trial, restores
/// a native document or changes the project-server identity by itself. The caller
/// must bind the completion to its current owner/operation epoch.
pub fn send(body: Value, done: impl FnOnce(Result<Reply, Error>) + Send + 'static) {
    let bytes = match request_bytes(&body) { Ok(bytes) => bytes, Err(error) => { done(Err(error)); return; } };
    send_bytes(Route::Account, bytes, done);
}

fn workspace_bytes(session: &str, operation: &Value) -> Result<Vec<u8>, Error> {
    let Some(action) = operation.get("action").and_then(Value::as_str) else { return Err(Error::InvalidRequest) };
    let allowed: &[&str] = match action {
        "list" | "profile" | "picture" | "remove-picture" => &[],
        "set-picture" => &["pixels"],
        "open" => &["id"],
        "set-profile" => &["name","revision"],
        "create" => &["name","packed"],
        "save" => &["id","revision","packed"],
        "delete" => &["id","revision"],
        "rename" => &["id","revision","name"],
        _ => return Err(Error::InvalidRequest),
    };
    let fields = operation.as_object().ok_or(Error::InvalidRequest)?;
    if session.is_empty() || session.len() > 2073 || fields.len()!=allowed.len()+1 ||
        allowed.iter().any(|key| !fields.contains_key(*key)) { return Err(Error::InvalidRequest); }
    let body = serde_json::json!({"tickets":{"session":session},"operation":operation});
    let bytes = serde_json::to_vec(&body).map_err(|_| Error::InvalidRequest)?;
    if bytes.len() > Route::Workspace.limit() { return Err(Error::InvalidRequest); }
    Ok(bytes)
}

/// Explicit private operations have their own route and size budget. A workspace
/// response cannot install a session or change the native editor by itself.
pub fn send_workspace(session: &str, operation: &Value, done: impl FnOnce(Result<Reply, Error>) + Send + 'static) {
    match workspace_bytes(session, operation) {
        Ok(bytes) => send_bytes(Route::Workspace, bytes, done),
        Err(error) => done(Err(error)),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_config() -> ureq::config::Config {
    ureq::Agent::config_builder()
        .max_redirects(0).max_redirects_will_error(true)
        .http_status_as_error(false)
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .build()
}

#[cfg(not(target_arch = "wasm32"))]
fn send_bytes(route: Route, bytes: Vec<u8>, done: impl FnOnce(Result<Reply, Error>) + Send + 'static) {
    std::thread::spawn(move || {
        use std::io::Read;
        let result = (|| {
            let agent: ureq::Agent = native_config().into();
            let mut response = agent.post(route.endpoint()).header("Origin", ORIGIN)
                .header("Content-Type", "application/json")
                .send(bytes.as_slice()).map_err(|_| Error::Unavailable)?;
            let status = response.status().as_u16();
            let mut bytes = Vec::new();
            response.body_mut().as_reader().take((route.limit() + 1) as u64)
                .read_to_end(&mut bytes).map_err(|_| Error::Unavailable)?;
            parse_reply(route, status, &bytes)
        })();
        done(result);
    });
}

#[cfg(target_arch = "wasm32")]
fn send_bytes(route: Route, bytes: Vec<u8>, done: impl FnOnce(Result<Reply, Error>) + Send + 'static) {
    use wasm_bindgen::{closure::Closure, JsCast, JsValue};
    use wasm_bindgen_futures::{spawn_local, JsFuture};
    spawn_local(async move {
        let result = async {
            let window = web_sys::window().ok_or(Error::Unavailable)?;
            if window.location().origin().map_err(|_| Error::Unavailable)? != ORIGIN {
                return Err(Error::InvalidRequest);
            }
            let controller = web_sys::AbortController::new().map_err(|_| Error::Unavailable)?;
            let init = web_sys::RequestInit::new();
            init.set_method("POST");
            init.set_mode(web_sys::RequestMode::Cors);
            init.set_credentials(web_sys::RequestCredentials::Omit);
            init.set_redirect(web_sys::RequestRedirect::Error);
            init.set_signal(Some(&controller.signal()));
            init.set_body(&JsValue::from_str(std::str::from_utf8(&bytes).map_err(|_| Error::InvalidRequest)?));
            let request = web_sys::Request::new_with_str_and_init(route.endpoint(), &init).map_err(|_| Error::Unavailable)?;
            request.headers().set("Content-Type", "application/json").map_err(|_| Error::Unavailable)?;
            let cancel = controller.clone();
            let timeout = Closure::wrap(Box::new(move || cancel.abort()) as Box<dyn FnMut()>);
            let timer = window.set_timeout_with_callback_and_timeout_and_arguments_0(timeout.as_ref().unchecked_ref(), 15_000)
                .map_err(|_| Error::Unavailable)?;
            let result = async {
                let response = JsFuture::from(window.fetch_with_request(&request)).await.map_err(|_| Error::Unavailable)?;
                let response: web_sys::Response = response.dyn_into().map_err(|_| Error::InvalidResponse)?;
                if response.url() != route.endpoint() { return Err(Error::InvalidResponse); }
                let status = response.status();
                let text = JsFuture::from(response.text().map_err(|_| Error::InvalidResponse)?)
                    .await.map_err(|_| Error::Unavailable)?.as_string().ok_or(Error::InvalidResponse)?;
                parse_reply(route, status, text.as_bytes())
            }.await;
            window.clear_timeout_with_handle(timer);
            drop(timeout);
            result
        }.await;
        done(result);
    });
}

#[cfg(test)]
mod tests;
