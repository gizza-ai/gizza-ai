//! Local files as tool input: `gizza tool image-resize url=./photo.png`.
//!
//! Media and document tools take a `url` and fetch it through the
//! `wafer-run/network` host service, which refuses local addresses. The CLI
//! registers a file the user named under a made-up URL and answers for exactly
//! that URL here, so the tools stay unchanged, never see a path, and cannot
//! reach any file that was not named.
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{bail, Context, Result};
use serde_json::Value;
use wafer_core::interfaces::network::service::{
    NetworkError, NetworkLimits, NetworkService, Request, Response,
};

/// `.invalid` is reserved (RFC 2606), so this can never be a real host.
const HOST_PREFIX: &str = "https://local-file.invalid/";

static REGISTERED: Mutex<Option<HashMap<String, PathBuf>>> = Mutex::new(None);

fn register(path: PathBuf) -> String {
    let name: String = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => (b as char).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect();
    // Unguessable, so a web page cannot redirect a tool to a registered file.
    let token = RandomState::new().build_hasher().finish();
    let url = format!("{HOST_PREFIX}{token:016x}/{name}");
    REGISTERED
        .lock()
        .unwrap()
        .get_or_insert_default()
        .insert(url.clone(), path);
    url
}

/// Replace a local path in `body.url` with a URL [`LocalFiles`] will serve.
/// Only tools that take a file (`url` or `ref`) qualify: elsewhere `url` is data.
/// With `allowed_dir`, files outside it are refused (used by `gizza mcp`).
pub fn resolve(schema: &Value, body: &mut Value, allowed_dir: Option<&Path>) -> Result<()> {
    let takes_file = |k| schema["properties"].get(k).is_some();
    if !(takes_file("url") && takes_file("ref")) {
        return Ok(());
    }
    let Some(given) = body.get("url").and_then(Value::as_str) else {
        return Ok(());
    };
    let raw = match given.split_once("://") {
        Some(("file", rest)) => rest,
        Some(_) => return Ok(()),
        None if given.starts_with("data:") => return Ok(()),
        None => given,
    };
    let path = Path::new(raw)
        .canonicalize()
        .with_context(|| format!("cannot read file '{raw}' (pass a path or an http(s) URL)"))?;
    if !path.is_file() {
        bail!("'{raw}' is not a file");
    }
    if let Some(dir) = allowed_dir {
        let dir = dir.canonicalize().context("allowed directory")?;
        if !path.starts_with(&dir) {
            bail!("'{raw}' is outside the allowed directory {}", dir.display());
        }
    }
    body["url"] = Value::String(register(path));
    Ok(())
}

/// MIME type by extension; the tools check it against the kind they accept.
fn mime(path: &Path) -> &'static str {
    let ext = path.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "avif" => "image/avif",
        "heic" => "image/heic",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "aif" | "aiff" => "audio/aiff",
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "zip" => "application/zip",
        "epub" => "application/epub+zip",
        "json" => "application/json",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "txt" | "md" | "log" => "text/plain",
        _ => "application/octet-stream",
    }
}

/// Serves registered files; every other request goes to `inner`.
pub struct LocalFiles<N>(pub N);

#[async_trait::async_trait]
impl<N: NetworkService> NetworkService for LocalFiles<N> {
    async fn do_request(&self, req: &Request) -> std::result::Result<Response, NetworkError> {
        if !req.url.starts_with(HOST_PREFIX) {
            return self.0.do_request(req).await;
        }
        let path = REGISTERED
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|files| files.get(&req.url).cloned());
        let (status_code, content_type, body) = match path.map(|p| (mime(&p), std::fs::read(&p))) {
            Some((mime, Ok(bytes))) => (200, mime, bytes),
            _ => (404, "text/plain", Vec::new()),
        };
        Ok(Response {
            status_code,
            headers: HashMap::from([("content-type".into(), vec![content_type.into()])]),
            body,
        })
    }

    async fn buffered_deadline(&self) {
        self.0.buffered_deadline().await
    }

    fn configure(&self, limits: NetworkLimits) {
        self.0.configure(limits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn file_tool() -> Value {
        json!({"properties": {"url": {}, "ref": {}}})
    }

    #[test]
    fn paths_become_urls_and_urls_stay() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("my photo é.png");
        std::fs::write(&file, b"x").unwrap();
        for given in [file.display().to_string(), format!("file://{}", file.display())] {
            let mut body = json!({"url": given});
            resolve(&file_tool(), &mut body, None).unwrap();
            let url = body["url"].as_str().unwrap();
            assert!(url.starts_with(HOST_PREFIX) && url.ends_with("/my%20photo%20%C3%A9.png"), "{url}");
        }
        let mut body = json!({"url": "https://example.com/a.png"});
        resolve(&file_tool(), &mut body, None).unwrap();
        assert_eq!(body["url"], "https://example.com/a.png");
        // A tool whose `url` is not a file input keeps its argument.
        let mut body = json!({"url": file.display().to_string()});
        resolve(&json!({"properties": {"url": {}}}), &mut body, None).unwrap();
        assert_eq!(body["url"], file.display().to_string());
    }

    #[test]
    fn missing_files_and_escapes_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let allowed = dir.path().join("allowed");
        std::fs::create_dir(&allowed).unwrap();
        std::fs::write(dir.path().join("secret.png"), b"x").unwrap();
        std::fs::write(allowed.join("ok.png"), b"x").unwrap();
        let go = |p: PathBuf| resolve(&file_tool(), &mut json!({"url": p.display().to_string()}), Some(&allowed));
        assert!(go(allowed.join("ok.png")).is_ok());
        assert!(go(allowed.join("../secret.png")).unwrap_err().to_string().contains("outside"));
        assert!(go(allowed.join("nope.png")).unwrap_err().to_string().contains("cannot read"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.path().join("secret.png"), allowed.join("link.png")).unwrap();
            assert!(go(allowed.join("link.png")).unwrap_err().to_string().contains("outside"));
        }
    }
}
