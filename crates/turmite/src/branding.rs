//! Project branding on the checkout: logo processing, what the pages show, return URL rules.

use std::io::Cursor;

use image::{ImageFormat, ImageReader, imageops::FilterType};

use crate::{
    app::App,
    db::BrandingRow,
    error::{Error, Result},
    theme::{self, Theme},
};

/// Largest logo file accepted.
pub const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;
/// Largest side of a stored logo.
pub const LOGO_SIDE: u32 = 512;
const MAX_SOURCE_SIDE: u32 = 8192;
const MAX_SOURCE_PIXELS: u64 = 40_000_000;

pub const MAX_MESSAGE: usize = 280;

/// Check, scale to fit 512x512 and re-encode a PNG, JPEG or WebP logo as PNG.
/// Returns the PNG and a short hash for its URL.
pub fn process_logo(bytes: &[u8]) -> Result<(Vec<u8>, String)> {
    if bytes.len() > MAX_LOGO_BYTES {
        return Err(Error::BadRequest("The logo is larger than 2 MB.".into()));
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
    if head.trim_start().starts_with('<') || head.contains("<svg") {
        return Err(Error::BadRequest("SVG logos are not accepted. Use a PNG, JPEG or WebP image.".into()));
    }
    let format = image::guess_format(bytes).map_err(|_| Error::BadRequest("Use a PNG, JPEG or WebP image.".into()))?;
    if !matches!(format, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP) {
        return Err(Error::BadRequest("Use a PNG, JPEG or WebP image.".into()));
    }
    // Read the size from the header before decoding any pixels.
    let (w, h) = ImageReader::with_format(Cursor::new(bytes), format)
        .into_dimensions()
        .map_err(|_| Error::BadRequest("The image file is damaged.".into()))?;
    if w == 0 || h == 0 || w > MAX_SOURCE_SIDE || h > MAX_SOURCE_SIDE || u64::from(w) * u64::from(h) > MAX_SOURCE_PIXELS {
        return Err(Error::BadRequest(format!("The image is {w}x{h} pixels. Use at most {MAX_SOURCE_SIDE} pixels on each side.")));
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode().map_err(|_| Error::BadRequest("The image file is damaged.".into()))?;
    let img = if w > LOGO_SIDE || h > LOGO_SIDE { img.resize(LOGO_SIDE, LOGO_SIDE, FilterType::Lanczos3) } else { img };
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png).map_err(|e| Error::Internal(format!("logo encode: {e}")))?;
    let hash = crate::crypto::sha256_hex(&out)[..16].to_string();
    Ok((out, hash))
}

/// Download a logo from an https URL (public hosts only on mainnet), at most 2 MB.
pub async fn fetch_logo(app: &App, url: &str) -> Result<Vec<u8>> {
    crate::netguard::check_target(app, url).await?;
    let client = crate::netguard::webhook_client(app)?;
    let mut resp = client.get(url).send().await.map_err(|_| Error::BadRequest("The logo URL cannot be reached.".into()))?;
    if !resp.status().is_success() {
        return Err(Error::BadRequest(format!("The logo URL returned HTTP {}.", resp.status().as_u16())));
    }
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|_| Error::BadRequest("The logo download failed.".into()))? {
        body.extend_from_slice(&chunk);
        if body.len() > MAX_LOGO_BYTES {
            return Err(Error::BadRequest("The logo is larger than 2 MB.".into()));
        }
    }
    Ok(body)
}

/// What every customer page needs from the branding.
#[derive(Clone, Debug)]
pub struct Look {
    pub store: String,
    /// Attributes of the `<html>` element, as HTML.
    pub attributes: String,
    /// Value of the `color-scheme` meta element.
    pub schemes: &'static str,
    /// Path of the style sheet with the project's theme, or empty.
    pub stylesheet: String,
    /// Path of the logo, or empty.
    pub logo: String,
    pub initial: String,
    /// The line "Payments by Turmite".
    pub credit: bool,
    pub message: String,
    pub support_email: String,
    pub support_url: String,
}

impl Look {
    pub fn new(app: &App, b: &BrandingRow) -> Self {
        let logo = match &b.logo_hash {
            Some(h) => app.path(&format!("/branding/{}/logo-{h}.png", b.project_id)),
            None => String::new(),
        };
        Look {
            store: b.name.clone(),
            attributes: b.theme.attributes(),
            schemes: b.theme.schemes(),
            stylesheet: match theme::sheet(&b.theme, &b.theme_css) {
                s if s.is_empty() => String::new(),
                s => app.path(&format!("/branding/{}/theme-{}.css", b.project_id, theme::sheet_hash(&s))),
            },
            logo,
            credit: b.theme.credit,
            initial: b.name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default(),
            message: b.message.clone().unwrap_or_default(),
            support_email: b.support_email.clone().unwrap_or_default(),
            support_url: b.support_url.clone().unwrap_or_default(),
        }
    }

    /// The look of a page without a project.
    pub fn plain() -> Self {
        let t = Theme::default();
        Look {
            store: String::new(),
            attributes: t.attributes(),
            schemes: t.schemes(),
            stylesheet: String::new(),
            logo: String::new(),
            initial: String::new(),
            credit: true,
            message: String::new(),
            support_email: String::new(),
            support_url: String::new(),
        }
    }

    pub async fn load(app: &App, project_id: i64) -> Result<Self> {
        Ok(Self::new(app, &app.store.branding(project_id).await?))
    }

    /// The store name for sentences and buttons. The full name is at the top of the page.
    pub fn short_store(&self) -> String {
        const MAX: usize = 32;
        if self.store.chars().count() <= MAX {
            return self.store.clone();
        }
        let cut: String = self.store.chars().take(MAX - 1).collect();
        format!("{}…", cut.trim_end())
    }

    pub fn has_support(&self) -> bool {
        !self.support_email.is_empty() || !self.support_url.is_empty()
    }
}

/// Parse a list of host names (comma, space or line separated).
pub fn parse_hosts(input: &str) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for raw in input.split([',', ' ', '\n', '\r', '\t']).map(str::trim).filter(|s| !s.is_empty()) {
        let h = raw.trim_end_matches('.').to_ascii_lowercase();
        if !valid_host(&h) {
            return Err(Error::BadRequest(format!("`{raw}` is not a host name.")));
        }
        if !out.contains(&h) {
            out.push(h);
        }
    }
    if out.len() > 50 {
        return Err(Error::BadRequest("Use at most 50 return hosts.".into()));
    }
    Ok(out)
}

/// A DNS host name: letters, digits, dashes and dots, with a dot.
pub fn valid_host(h: &str) -> bool {
    h.len() <= 253
        && h.contains('.')
        && h.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        && !h.rsplit('.').next().is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_digit()))
}

/// True when `url`'s host is in `hosts`, or `hosts` is empty.
pub fn host_allowed(hosts: &[String], url: &str) -> bool {
    if hosts.is_empty() {
        return true;
    }
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.trim_end_matches('.').to_ascii_lowercase()))
        .is_some_and(|h| hosts.contains(&h))
}

/// Refuse redirect URLs whose host is not in the project's allowed return hosts.
pub async fn check_return_hosts(app: &App, project_id: i64, urls: &[(&str, &Option<String>)]) -> Result<()> {
    let hosts = app.store.branding(project_id).await?.return_hosts;
    for (name, url) in urls {
        if let Some(u) = url.as_deref().filter(|s| !s.is_empty())
            && !host_allowed(&hosts, u)
        {
            return Err(Error::BadRequest(format!("The host of `{name}` is not an allowed return host of this project.")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        assert_eq!(
            parse_hosts("Shop.example.com, pay.example.com\nshop.example.com").unwrap(),
            vec!["shop.example.com", "pay.example.com"]
        );
        assert!(parse_hosts("not a host!").is_err());
        assert!(parse_hosts("localhost").is_err());
        assert!(parse_hosts("1.2.3.4").is_err());
        let hosts = vec!["shop.example.com".to_string()];
        assert!(host_allowed(&hosts, "https://shop.example.com/thanks"));
        assert!(!host_allowed(&hosts, "https://evil.example.com/"));
        assert!(host_allowed(&[], "https://anything.example/"));
    }
}
