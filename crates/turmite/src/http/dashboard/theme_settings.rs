//! Project settings for the look of the checkout: theme, logo and custom CSS.

use std::collections::HashMap;

use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Multipart, RawForm, RawQuery, State},
    routing::{get, post},
};
use serde::Deserialize;

use super::{DashResult, Proj, ProjectRole, Shell, checkout_settings::check_link, err_redirect, ok_redirect, page};
use crate::{
    app::App,
    branding::{self, Look},
    error::Error,
    theme::{self, Color, MAX_RADIUS, Named, Palette, Preset, Theme},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/p/{pid}/settings/theme", get(theme_page).post(save_theme))
        .route("/p/{pid}/settings/theme/json", post(save_json))
        .route("/p/{pid}/settings/theme/css", post(save_css))
        .route("/p/{pid}/settings/theme/logo", post(save_logo).layer(DefaultBodyLimit::max(branding::MAX_LOGO_BYTES + 256 * 1024)))
}

// ---- the form ----------------------------------------------------------------------

/// The theme in the fields of the settings form, or `None` when the form is not in `query`. It is not
/// checked: the preview shows every theme, and only a readable one is saved.
pub(super) fn theme_from_form(query: &str) -> Result<Option<Theme>, Error> {
    let form: HashMap<_, _> = url::form_urlencoded::parse(query.as_bytes()).into_owned().collect();
    if !form.contains_key("mode") {
        return Ok(None);
    }
    let get = |name: &str| form.get(name).map(String::as_str).unwrap_or("");
    let color = |name: &str| {
        let v = get(name);
        Color::parse(v).ok_or_else(|| Error::BadRequest(format!("`{v}` is not a colour. Enter a hex value such as #1d4ed8.")))
    };
    let palette = |scheme: &str| -> Result<Palette, Error> {
        Ok(Palette {
            page: color(&format!("{scheme}_page"))?,
            card: color(&format!("{scheme}_card"))?,
            text: color(&format!("{scheme}_text"))?,
            accent: color(&format!("{scheme}_accent"))?,
        })
    };
    fn name<T: Named>(v: &str) -> Result<T, Error> {
        T::parse(v).ok_or_else(|| Error::BadRequest(format!("`{v}` is not a choice of the theme.")))
    }
    Ok(Some(Theme {
        mode: name(get("mode"))?,
        light: palette("light")?,
        dark: palette("dark")?,
        radius: get("radius").parse().map_err(|_| Error::BadRequest(format!("The corner radius is 0 to {MAX_RADIUS}.")))?,
        button: name(get("button"))?,
        card: name(get("card"))?,
        background: name(get("background"))?,
        font: name(get("font"))?,
        logo: name(get("logo"))?,
        logo_size: name(get("logo_size"))?,
        align: name(get("align"))?,
        qr_accent: form.contains_key("qr_accent"),
        credit: form.contains_key("credit"),
    }))
}

struct Swatch {
    label: &'static str,
    hint: &'static str,
    /// Field name and value for the light and the dark palette.
    fields: [(String, Color); 2],
}

fn swatches(t: &Theme) -> Vec<Swatch> {
    let row = |label, hint, name: &str, of: fn(&Palette) -> Color| Swatch {
        label,
        hint,
        fields: [(format!("light_{name}"), of(&t.light)), (format!("dark_{name}"), of(&t.dark))],
    };
    vec![
        row("Page", "Behind the card", "page", |p| p.page),
        row("Card", "Behind the text", "card", |p| p.card),
        row("Text", "The other greys follow it", "text", |p| p.text),
        row("Accent", "Buttons, progress, countdown", "accent", |p| p.accent),
    ]
}

/// One set of radio buttons.
struct Choice {
    name: &'static str,
    label: &'static str,
    hint: &'static str,
    /// The attribute of the checkout page that the live preview changes, or empty.
    attr: &'static str,
    options: Vec<(&'static str, String, bool)>,
}

fn choice<T: Named>(name: &'static str, label: &'static str, attr: &'static str, value: T, hint: &'static str) -> Choice {
    let title = |s: &str| s[..1].to_uppercase() + &s[1..];
    let options = T::ALL.iter().map(|v| (v.as_str(), title(v.as_str()), *v == value)).collect();
    Choice { name, label, hint, attr, options }
}

#[derive(Template)]
#[template(path = "dashboard/settings_theme.html")]
struct ThemePage {
    shell: Shell,
    pid: i64,
    tab: &'static str,
    can_edit: bool,
    /// The form shows values that are not saved.
    unsaved: bool,
    theme: Theme,
    presets: &'static [Preset],
    mode: Choice,
    swatches: Vec<Swatch>,
    choices: Vec<Choice>,
    logo: String,
    logo_url: String,
    saved_json: String,
    css: String,
    preview: String,
    /// The form as a query, for the first preview.
    preview_query: String,
}

/// `?preset=night` shows a ready-made theme, and the fields of the form show that theme. Both are not saved.
async fn theme_page(State(app): State<App>, p: Proj, RawQuery(query): RawQuery) -> DashResult {
    let query = query.unwrap_or_default();
    let b = app.store.branding(p.project.project_id).await?;
    let preset = url::form_urlencoded::parse(query.as_bytes()).find(|(k, _)| k == "preset").map(|(_, v)| v.into_owned());
    let preset = preset.and_then(|id| theme::presets().iter().find(|p| p.id == id)).map(|p| p.theme);
    let t = preset.or(theme_from_form(&query).ok().flatten()).unwrap_or(b.theme);
    let shell = Shell::new(&app, &p.user, Some(&p.project), "settings", "Theme").await;
    Ok(page(
        &app,
        &ThemePage {
            shell,
            pid: p.project.project_id,
            tab: "theme",
            can_edit: p.role >= ProjectRole::Admin,
            unsaved: t != b.theme,
            presets: theme::presets(),
            mode: choice("mode", "Scheme", "data-theme", t.mode, "Auto follows the customer's system."),
            swatches: swatches(&t),
            choices: vec![
                choice("font", "Font", "data-font", t.font, "Rounded and serif use fonts of the customer's device."),
                choice("background", "Background", "data-bg", t.background, ""),
                choice("card", "Card", "data-card", t.card, ""),
                choice("button", "Buttons", "", t.button, "Match follows the corners."),
                choice("align", "Header", "data-align", t.align, ""),
                choice("logo", "Logo shape", "data-logo", t.logo, "Wide shows the logo without the name."),
                choice("logo_size", "Logo size", "data-logo-size", t.logo_size, ""),
            ],
            logo: Look::new(&app, &b).logo,
            logo_url: b.logo_url.unwrap_or_default(),
            saved_json: b.theme.to_json(),
            css: b.theme_css,
            preview: format!("{}/settings/preview", p.base(&app)),
            preview_query: form_query(&t),
            theme: t,
        },
    ))
}

/// The fields of the settings form for a theme: the inverse of `theme_from_form`.
fn form_query(t: &Theme) -> String {
    let mut q = url::form_urlencoded::Serializer::new(String::new());
    for s in swatches(t) {
        for (name, value) in s.fields {
            q.append_pair(&name, &value.to_string());
        }
    }
    q.append_pair("mode", t.mode.as_str()).append_pair("radius", &t.radius.to_string());
    q.append_pair("button", t.button.as_str()).append_pair("card", t.card.as_str());
    q.append_pair("background", t.background.as_str()).append_pair("font", t.font.as_str());
    q.append_pair("logo", t.logo.as_str()).append_pair("logo_size", t.logo_size.as_str()).append_pair("align", t.align.as_str());
    for (name, on) in [("qr_accent", t.qr_accent), ("credit", t.credit)] {
        if on {
            q.append_pair(name, "1");
        }
    }
    q.finish()
}

async fn save(app: &App, p: &Proj, t: &Theme) -> Result<(), Error> {
    t.check()?;
    let pid = p.project.project_id;
    app.store.save_theme(pid, t).await?;
    p.audit(app, "project.theme", "project", Some(&pid.to_string()), serde_json::json!({ "theme": t })).await;
    Ok(())
}

async fn save_theme(State(app): State<App>, p: Proj, RawForm(body): RawForm) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/theme", p.base(&app));
    let form = String::from_utf8_lossy(&body);
    let t = match theme_from_form(&form) {
        Ok(Some(t)) => t,
        Ok(None) => return Ok(err_redirect(&app, &back, "The form is empty.")),
        Err(e) => return Ok(err_redirect(&app, &back, &e.public_message())),
    };
    match save(&app, &p, &t).await {
        Ok(()) => Ok(ok_redirect(&app, &back, "Theme saved.")),
        // Keep the values in the form, so the user can correct them.
        Err(e) => Ok(err_redirect(&app, &format!("{back}?{}", form_query(&t)), &e.public_message())),
    }
}

#[derive(Deserialize)]
struct JsonForm {
    #[serde(default)]
    json: String,
}

async fn save_json(State(app): State<App>, p: Proj, Form(f): Form<JsonForm>) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/theme", p.base(&app));
    let saved = match Theme::from_json(&f.json) {
        Ok(t) => save(&app, &p, &t).await,
        Err(e) => Err(e),
    };
    match saved {
        Ok(()) => Ok(ok_redirect(&app, &back, "Theme saved.")),
        Err(e) => Ok(err_redirect(&app, &back, &e.public_message())),
    }
}

#[derive(Deserialize)]
struct CssForm {
    #[serde(default)]
    css: String,
    #[serde(default)]
    totp: String,
}

/// Custom CSS can hide or replace what a customer reads, so it needs a two-factor code.
async fn save_css(State(app): State<App>, p: Proj, Form(f): Form<CssForm>) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/theme", p.base(&app));
    let css = f.css.replace("\r\n", "\n");
    let css = css.trim();
    if let Err(e) = theme::check_css(css) {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    if let Err(e) = p.user.check_totp(&app, Some(&f.totp)).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    let pid = p.project.project_id;
    app.store.save_theme_css(pid, css).await?;
    p.audit(&app, "project.theme_css", "project", Some(&pid.to_string()), serde_json::json!({ "css": css })).await;
    Ok(ok_redirect(&app, &back, if css.is_empty() { "Custom CSS removed." } else { "Custom CSS saved." }))
}

// ---- logo --------------------------------------------------------------------------

/// Upload a logo, fetch it from an https URL, or remove it.
async fn save_logo(State(app): State<App>, p: Proj, mut form: Multipart) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/theme", p.base(&app));
    let mut file: Option<Vec<u8>> = None;
    let mut url = String::new();
    let mut remove = false;
    loop {
        let field = match form.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) => return Ok(err_redirect(&app, &back, "The upload failed. Use a file of at most 2 MB.")),
        };
        match field.name().unwrap_or("") {
            "logo" => match field.bytes().await {
                Ok(b) if !b.is_empty() => file = Some(b.to_vec()),
                Ok(_) => {}
                Err(_) => return Ok(err_redirect(&app, &back, "The upload failed. Use a file of at most 2 MB.")),
            },
            "logo_url" => url = field.text().await.unwrap_or_default().trim().to_string(),
            "remove" => remove = true,
            _ => {}
        }
    }
    let pid = p.project.project_id;
    if remove {
        app.store.set_logo(pid, None, None).await?;
        p.audit(&app, "project.logo_remove", "project", Some(&pid.to_string()), serde_json::json!({})).await;
        return Ok(ok_redirect(&app, &back, "Logo removed."));
    }
    let (bytes, source_url) = match (file, url.is_empty()) {
        (Some(b), _) => (b, None),
        (None, false) => {
            let u = Some(url.clone());
            if check_link(&app, "Logo URL", &u).is_err() || !url.starts_with("https://") {
                return Ok(err_redirect(&app, &back, "Logo URL: enter an https:// URL."));
            }
            match branding::fetch_logo(&app, &url).await {
                Ok(b) => (b, Some(url.clone())),
                Err(e) => return Ok(err_redirect(&app, &back, &e.public_message())),
            }
        }
        (None, true) => return Ok(err_redirect(&app, &back, "Choose an image file or enter a URL.")),
    };
    // Decoding and scaling take CPU time: not on a thread that serves requests.
    let processed =
        tokio::task::spawn_blocking(move || branding::process_logo(&bytes)).await.map_err(|e| Error::Internal(format!("logo: {e}")))?;
    let (png, hash) = match processed {
        Ok(r) => r,
        Err(e) => return Ok(err_redirect(&app, &back, &e.public_message())),
    };
    app.store.set_logo(pid, Some((&png, &hash)), source_url.as_deref()).await?;
    p.audit(&app, "project.logo", "project", Some(&pid.to_string()), serde_json::json!({ "hash": hash, "url": source_url })).await;
    Ok(ok_redirect(&app, &back, "Logo saved."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_keeps_every_field_of_a_theme() {
        for p in theme::presets() {
            assert_eq!(theme_from_form(&form_query(&p.theme)).unwrap(), Some(p.theme), "{}", p.id);
        }
        assert_eq!(theme_from_form("state=waiting").unwrap(), None);
        assert!(theme_from_form("mode=auto").is_err());
        assert!(theme_from_form(&form_query(&Theme::default()).replace("mode=auto", "mode=red")).is_err());
    }
}
