use crate::storage::Message;
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::Sender};

pub enum Event {
    Models(Result<Vec<String>, String>),
    Delta(u64, String),
    Finished(u64, Result<(), String>),
    Speech(u64, Result<String, String>),
}
fn endpoint(base: &str, path: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(base).map_err(|_| "Invalid API base URL")?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if url.scheme() != "https" && !(local && url.scheme() == "http") {
        return Err("Use HTTPS, or HTTP on localhost.".into());
    }
    if !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() {
        return Err("The API base URL cannot contain credentials, a query or a fragment.".into());
    }
    Ok(format!("{}/{}", base.trim_end_matches('/'), path))
}
fn status_error(status: reqwest::StatusCode) -> String {
    match status.as_u16() {
        401 | 403 => "Access denied. Check your API key and account permissions.".into(),
        429 => "Rate limit reached. Try again shortly.".into(),
        n => format!("The provider returned HTTP {n}."),
    }
}
fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().connect_timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none()).build().map_err(|e| e.to_string())
}
pub async fn models(base: String, key: String) -> Result<Vec<String>, String> {
    if key.is_empty() { return Err("Enter an API key in Connection settings.".into()); }
    let response = client()?.get(endpoint(&base, "models")?).bearer_auth(key)
        .timeout(std::time::Duration::from_secs(45)).send().await
        .map_err(|_| "Could not reach the provider.".to_string())?;
    if !response.status().is_success() { return Err(status_error(response.status())); }
    let data: Value = response.json().await.map_err(|_| "Invalid model list".to_string())?;
    let mut ids: Vec<String> = data["data"].as_array().into_iter().flatten()
        .filter_map(|m| m["id"].as_str().map(str::to_owned)).collect();
    ids.sort(); ids.dedup();
    if ids.is_empty() { return Err("The provider returned no models.".into()); }
    Ok(ids)
}
pub async fn chat(base: String, key: String, model: String, prompt: String,
    temperature: f32, messages: Vec<Message>, id: u64, tx: Sender<Event>, cancel: Arc<AtomicBool>) -> Result<(), String> {
    if key.is_empty() { return Err("Enter an API key in Connection settings.".into()); }
    let mut wire = Vec::new();
    if !prompt.trim().is_empty() { wire.push(json!({"role":"system","content":prompt})); }
    for m in messages {
        let content = if let Some(image) = m.image {
            json!([{"type":"text","text":m.content},{"type":"image_url","image_url":{"url":image}}])
        } else { json!(m.content) };
        wire.push(json!({"role":m.role,"content":content}));
    }
    let response = client()?.post(endpoint(&base, "chat/completions")?).bearer_auth(key)
        .json(&json!({"model":model,"messages":wire,"temperature":temperature,"stream":true}))
        .send().await.map_err(|_| "Could not reach the provider.".to_string())?;
    if !response.status().is_success() { return Err(status_error(response.status())); }
    let mut stream = response.bytes_stream();
    let mut buffer = Vec::<u8>::new();
    loop {
        if cancel.load(Ordering::Relaxed) { return Ok(()); }
        let next = tokio::time::timeout(std::time::Duration::from_secs(90), stream.next()).await
            .map_err(|_| "The response timed out.".to_string())?;
        let Some(chunk) = next else { break; };
        let chunk = chunk.map_err(|_| "The response stream was interrupted.".to_string())?;
        buffer.extend_from_slice(&chunk);
        if buffer.len() > 8_000_000 { return Err("Invalid response stream.".into()); }
        while let Some(pos) = buffer.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = buffer.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line);
            let Some(raw) = line.trim().strip_prefix("data:") else { continue; };
            let raw = raw.trim();
            if raw == "[DONE]" { return Ok(()); }
            if let Ok(value) = serde_json::from_str::<Value>(raw) {
                if let Some(content) = value["choices"][0]["delta"]["content"].as_str() {
                    let _ = tx.send(Event::Delta(id, content.to_owned()));
                }
                if value.get("error").is_some() { return Err("The provider reported a streaming error.".into()); }
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn validates_endpoints() {
        assert!(endpoint("https://api.tokenrouter.io/v1", "models").is_ok());
        assert!(endpoint("http://example.com/v1", "models").is_err());
        assert!(endpoint("http://localhost:8080/v1", "models").is_ok());
        assert!(endpoint("https://user:pass@example.com", "models").is_err());
    }
    #[test] fn rate_limit_message() {
        assert!(status_error(reqwest::StatusCode::TOO_MANY_REQUESTS).contains("Rate limit"));
    }
}
