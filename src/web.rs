//! Dashboard front end: the Astro build in `web/dist`, embedded into the
//! binary at compile time (read from disk in debug builds).
//!
//! Build it with `npm run build` inside `web/` before `cargo build --release`.

use bytes::Bytes;
use http_body_util::Full;
use hyper::{Response, StatusCode};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "web/dist/"]
struct Assets;

/// Paths served without a session: the login page and its static files.
pub fn is_public(path: &str) -> bool {
    path == "/login"
        || path == "/login/"
        || path.starts_with("/_astro/")
        || path == "/favicon.svg"
}

/// Looks up `path` in the build output: the file itself, then
/// `path/index.html` (Astro's directory format).
pub fn serve(path: &str) -> Option<Response<Full<Bytes>>> {
    let trimmed = path.trim_start_matches('/').trim_end_matches('/');
    if trimmed.split('/').any(|seg| seg == "..") {
        return None;
    }
    let candidates = if trimmed.is_empty() {
        vec!["index.html".to_string()]
    } else {
        vec![trimmed.to_string(), format!("{}/index.html", trimmed)]
    };

    for name in candidates {
        if let Some(file) = Assets::get(&name) {
            let mime = file.metadata.mimetype().to_string();
            let cache = if name.starts_with("_astro/") {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            };
            return Some(
                Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", mime)
                    .header("Cache-Control", cache)
                    .body(Full::new(Bytes::from(file.data.into_owned())))
                    .unwrap(),
            );
        }
    }
    None
}

pub fn is_built() -> bool {
    Assets::get("admin/index.html").is_some()
}

/// Shown when the binary was built before the front end.
pub fn not_built() -> Response<Full<Bytes>> {
    Response::builder()
        .status(StatusCode::SERVICE_UNAVAILABLE)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(Full::new(Bytes::from(
            "Gyroxide dashboard is not built.\nRun `npm install && npm run build` in web/, then rebuild the binary.",
        )))
        .unwrap()
}
