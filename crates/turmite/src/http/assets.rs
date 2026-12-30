//! Static files compiled into the binary.

use std::{borrow::Cow, sync::LazyLock};

use axum::{
    Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

use crate::{app::App, http::hosts};

struct Asset {
    name: &'static str,
    mime: &'static str,
    body: &'static [u8],
}

const ASSETS: &[Asset] = &[
    Asset { name: "dashboard.css", mime: "text/css; charset=utf-8", body: include_bytes!("../../assets/dashboard.css") },
    Asset { name: "dashboard.js", mime: "text/javascript; charset=utf-8", body: include_bytes!("../../assets/dashboard.js") },
    Asset { name: "checkout.css", mime: "text/css; charset=utf-8", body: include_bytes!("../../assets/checkout.css") },
    Asset { name: "transitions.css", mime: "text/css; charset=utf-8", body: include_bytes!("../../assets/transitions.css") },
    // Written by site/scripts/subset-fonts.py. The ext files load only for characters outside the core.
    Asset { name: "fonts/inter-core.woff2", mime: "font/woff2", body: include_bytes!("../../assets/fonts/inter-core.woff2") },
    Asset { name: "fonts/inter-ext.woff2", mime: "font/woff2", body: include_bytes!("../../assets/fonts/inter-ext.woff2") },
    Asset {
        name: "fonts/jetbrains-mono-core.woff2",
        mime: "font/woff2",
        body: include_bytes!("../../assets/fonts/jetbrains-mono-core.woff2"),
    },
    Asset {
        name: "fonts/jetbrains-mono-ext.woff2",
        mime: "font/woff2",
        body: include_bytes!("../../assets/fonts/jetbrains-mono-ext.woff2"),
    },
    Asset { name: "favicon.svg", mime: "image/svg+xml", body: include_bytes!("../../assets/favicon.svg") },
];

/// The content of each file as the server sends it. The comments in the style sheets are for this repository.
static BODIES: LazyLock<Vec<Cow<'static, [u8]>>> = LazyLock::new(|| {
    let served = |a: &Asset| match std::str::from_utf8(a.body) {
        Ok(css) if a.name.ends_with(".css") => Cow::Owned(without_comments(css).into_bytes()),
        _ => Cow::Borrowed(a.body),
    };
    ASSETS.iter().map(served).collect()
});

static ETAGS: LazyLock<Vec<String>> =
    LazyLock::new(|| BODIES.iter().map(|body| format!("\"{}\"", &crate::crypto::sha256_hex(body)[..16])).collect());

static VERSION: LazyLock<String> = LazyLock::new(|| crate::crypto::sha256_hex(ETAGS.concat().as_bytes())[..12].to_string());

/// Version of the static files, for `?v=` in the pages. A new release gets new URLs, so a browser
/// never shows new pages with an old style sheet.
pub fn version() -> &'static str {
    &VERSION
}

#[derive(serde::Deserialize, Default)]
struct AssetQuery {
    #[serde(default)]
    v: String,
}

pub fn routes() -> Router<App> {
    Router::new().route("/assets/{*path}", get(asset)).route("/favicon.svg", get(favicon))
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Not found.").into_response()
}

async fn asset(State(app): State<App>, Path(path): Path<String>, Query(q): Query<AssetQuery>, headers: HeaderMap) -> Response {
    match path.as_str() {
        "favicon.svg" => favicon(State(app), headers).await,
        // A checkout domain has no dashboard, so it does not serve the files of one.
        "dashboard.css" | "dashboard.js" if !matches!(hosts::checkout_domain_project(&app, &headers).await, Ok(None)) => not_found(),
        _ => serve(&path, &q.v, &headers),
    }
}

/// The icon of a page without one of its own. A checkout domain with its own brand shows the logo of the shop.
async fn favicon(State(app): State<App>, headers: HeaderMap) -> Response {
    let logo = match hosts::own_brand(&app, &headers).await {
        Ok(None) => return serve("favicon.svg", "", &headers),
        Ok(Some(b)) => match b.logo_hash {
            Some(hash) => app.store.logo_png(b.project_id, &hash).await,
            None => Ok(None),
        },
        Err(e) => Err(e),
    };
    match logo {
        Ok(Some(png)) => ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=3600")], png).into_response(),
        Ok(None) => not_found(),
        Err(e) => {
            e.log();
            not_found()
        }
    }
}

/// A style sheet without its comments and the empty lines that they leave.
fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find(['/', '"', '\'']) {
        let (before, tail) = rest.split_at(at);
        out.push_str(before);
        let taken = if tail.starts_with("/*") {
            tail.find("*/").map_or(tail.len(), |end| end + 2)
        } else {
            let quote = &tail[..1];
            // A string can hold `/*`. No string in these files has an escaped quote.
            let end = if quote == "/" { 1 } else { tail[1..].find(quote).map_or(tail.len(), |end| end + 2) };
            out.push_str(&tail[..end]);
            end
        };
        rest = &tail[taken..];
    }
    out.push_str(rest);
    out.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

fn serve(path: &str, v: &str, headers: &HeaderMap) -> Response {
    let Some(i) = ASSETS.iter().position(|a| a.name == path) else {
        return not_found();
    };
    let etag = &ETAGS[i];
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        return StatusCode::NOT_MODIFIED.into_response();
    }
    let a = &ASSETS[i];
    let mut r = BODIES[i].clone().into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(a.mime));
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(if v == version() { "public, max-age=31536000, immutable" } else { "public, max-age=3600" }),
    );
    if let Ok(v) = HeaderValue::from_str(etag) {
        h.insert(header::ETAG, v);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_go_and_rules_stay() {
        let css = "/* a */\n.a{content:\"/* no */\";b:url(x/y)}/* c\n d */\n\n.b{} /* e */\n";
        assert_eq!(without_comments(css), ".a{content:\"/* no */\";b:url(x/y)}\n.b{}");
        assert_eq!(without_comments("a{b:'x'}/* open"), "a{b:'x'}");
        for (a, body) in ASSETS.iter().zip(BODIES.iter()).filter(|(a, _)| a.name.ends_with(".css")) {
            let served = std::str::from_utf8(body).unwrap();
            assert!(!served.contains("/*") && !served.contains("*/"), "{}", a.name);
            assert!(!served.contains("\\\"") && !served.contains("\\'"), "{}: without_comments reads no escaped quotes", a.name);
            let braces = |s: &str| (s.matches('{').count(), s.matches('}').count());
            let source = split_out_comments(std::str::from_utf8(a.body).unwrap());
            assert_eq!(braces(served), braces(&source), "{}", a.name);
        }
        for name in ["checkout.css", "transitions.css"] {
            let i = ASSETS.iter().position(|a| a.name == name).unwrap();
            assert!(!String::from_utf8_lossy(&BODIES[i]).to_lowercase().contains("turmite"), "{name}");
        }
    }

    /// The source without comments, made in another way.
    fn split_out_comments(css: &str) -> String {
        css.split("/*").enumerate().map(|(i, part)| if i == 0 { part } else { part.split_once("*/").map_or("", |p| p.1) }).collect()
    }
}
