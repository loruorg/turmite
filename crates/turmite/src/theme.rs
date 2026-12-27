//! The checkout theme of a project: colours, shape, type, background and logo. The project picks a few values.
//! This module derives every other shade and keeps text readable. `site/src/lib/theme.ts` has the same colour
//! rules for the demo on the website, and `tests/fixtures/palettes.json` keeps both equal.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Longest custom style sheet, in bytes.
pub const MAX_CSS: usize = 20_000;
pub const MAX_RADIUS: u8 = 28;

/// `#rrggbb`, lowercase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color([u8; 3]);

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b])
    }

    /// `#abc`, `#aabbcc`, or the same without `#`.
    pub fn parse(s: &str) -> Option<Self> {
        let h = s.trim().trim_start_matches('#');
        if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let full: String = match h.len() {
            6 => h.into(),
            3 => h.chars().flat_map(|c| [c, c]).collect(),
            _ => return None,
        };
        let v = |i: usize| u8::from_str_radix(&full[i..i + 2], 16).ok();
        Some(Self([v(0)?, v(2)?, v(4)?]))
    }

    /// WCAG relative luminance.
    fn luminance(self) -> f64 {
        let lin = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(self.0[0]) + 0.7152 * lin(self.0[1]) + 0.0722 * lin(self.0[2])
    }

    /// WCAG contrast ratio, 1 to 21.
    pub fn contrast(self, other: Color) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// This colour with `t` (0 to 1) of `other` in it.
    fn mix(self, other: Color, t: f64) -> Color {
        let c = |i: usize| (f64::from(self.0[i]) + (f64::from(other.0[i]) - f64::from(self.0[i])) * t).round() as u8;
        Color([c(0), c(1), c(2)])
    }

    /// The nearest step toward `goal` that has the contrast `min` on `ground`.
    fn until(self, goal: Color, ground: Color, min: f64) -> Color {
        (0..=20).map(|i| self.mix(goal, f64::from(i) * 0.05)).find(|c| c.contrast(ground) >= min).unwrap_or(goal)
    }

    fn is_dark(self) -> bool {
        self.luminance() < 0.18
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0[0], self.0[1], self.0[2])
    }
}

impl From<Color> for String {
    fn from(c: Color) -> String {
        c.to_string()
    }
}

impl TryFrom<String> for Color {
    type Error = String;
    fn try_from(s: String) -> std::result::Result<Self, String> {
        Color::parse(&s).ok_or_else(|| format!("`{s}` is not a colour like #1d4ed8"))
    }
}

const BLACK: Color = Color::new(0x0a, 0x0a, 0x0a);
const WHITE: Color = Color::new(0xff, 0xff, 0xff);

/// The colours that a project picks for one scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub page: Color,
    pub card: Color,
    pub text: Color,
    pub accent: Color,
}

impl Palette {
    pub const LIGHT: Palette = Palette { page: Color::new(0xf5, 0xf5, 0xf4), card: WHITE, text: BLACK, accent: BLACK };
    pub const DARK: Palette = Palette {
        page: Color::new(0x08, 0x08, 0x08),
        card: Color::new(0x11, 0x11, 0x11),
        text: Color::new(0xf4, 0xf4, 0xf4),
        accent: Color::new(0xf4, 0xf4, 0xf4),
    };

    /// Every colour token of checkout.css for this palette.
    pub fn tokens(&self) -> Vec<(&'static str, Color)> {
        let Palette { page, card, text, .. } = *self;
        let shade = |t: f64| card.mix(text, t);
        // A button must stand out from the card a little. Lines and rings in the accent need more.
        let accent = self.accent.until(text, card, 1.3);
        let (ok, bad) = if card.is_dark() {
            (Color::new(0x3f, 0xc7, 0x7a), Color::new(0xff, 0x6a, 0x5c))
        } else {
            (Color::new(0x0b, 0x7a, 0x36), Color::new(0xc4, 0x2b, 0x1c))
        };
        vec![
            ("bg", page),
            ("card", card),
            ("fg", text),
            ("fg-2", shade(0.8)),
            // On the card and on the page: the footer has it too.
            ("muted", shade(0.62).until(text, card, 4.5).until(text, page, 4.5)),
            ("faint", shade(0.48)),
            ("line", shade(0.09)),
            ("line-2", shade(0.15)),
            ("cell", shade(0.1)),
            ("well", shade(0.03)),
            ("well-2", shade(0.065)),
            ("ok", ok.until(text, card, 4.5)),
            ("ok-bg", card.mix(ok, 0.1)),
            ("bad", bad.until(text, card, 4.5)),
            ("bad-bg", card.mix(bad, 0.1)),
            ("accent", accent),
            ("accent-fg", if accent.contrast(WHITE) >= accent.contrast(BLACK) { WHITE } else { BLACK }),
            ("mark", accent.until(text, card, 3.0)),
        ]
    }
}

/// A closed set of names: serde, form values and HTML attributes use the same text.
pub trait Named: Copy + PartialEq + Sized + 'static {
    const ALL: &'static [Self];
    fn as_str(self) -> &'static str;
    fn parse(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.as_str() == s)
    }
}

macro_rules! names {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { #[default] $(#[serde(rename = $text)] $variant),+ }
        impl Named for $name {
            const ALL: &'static [$name] = &[$($name::$variant),+];
            fn as_str(self) -> &'static str { match self { $($name::$variant => $text),+ } }
        }
    };
}

names!(
    /// Which palette a customer sees. `auto` follows the customer's system.
    Mode { Auto = "auto", Light = "light", Dark = "dark" }
);
names!(Button { Match = "match", Pill = "pill" });
names!(Card { Outline = "outline", Shadow = "shadow", Flat = "flat" });
names!(Background { Plain = "plain", Dots = "dots", Grid = "grid", Glow = "glow" });
names!(
    /// Fonts of the customer's device, except the two that the server ships.
    Font { Inter = "inter", System = "system", Rounded = "rounded", Serif = "serif", Mono = "mono" }
);
names!(
    /// `wide` shows the logo alone, without the store name.
    Logo { Badge = "badge", Circle = "circle", Wide = "wide" }
);
names!(LogoSize { Small = "small", Medium = "medium", Large = "large" });
names!(Align { Left = "left", Center = "center" });

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Theme {
    pub mode: Mode,
    pub light: Palette,
    pub dark: Palette,
    /// Corner radius of the card in pixels. The other corners follow it.
    pub radius: u8,
    pub button: Button,
    pub card: Card,
    pub background: Background,
    pub font: Font,
    pub logo: Logo,
    pub logo_size: LogoSize,
    pub align: Align,
    /// QR code in the accent colour, darkened until a camera reads it well.
    pub qr_accent: bool,
    /// The line "Payments by Turmite".
    pub credit: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            mode: Mode::Auto,
            light: Palette::LIGHT,
            dark: Palette::DARK,
            radius: 18,
            button: Button::Match,
            card: Card::Outline,
            background: Background::Plain,
            font: Font::Inter,
            logo: Logo::Badge,
            logo_size: LogoSize::Small,
            align: Align::Left,
            qr_accent: false,
            credit: true,
        }
    }
}

/// A ready-made theme.
#[derive(Clone, Debug, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub theme: Theme,
}

impl Preset {
    /// The palette that shows this theme best.
    pub fn palette(&self) -> Palette {
        if self.theme.mode == Mode::Dark { self.theme.dark } else { self.theme.light }
    }
}

/// The ready-made themes. The demo on the website reads the same file.
pub fn presets() -> &'static [Preset] {
    static PRESETS: std::sync::LazyLock<Vec<Preset>> =
        std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../assets/themes.json")).expect("assets/themes.json"));
    &PRESETS
}

impl Theme {
    /// A theme from its JSON, checked.
    pub fn from_json(json: &str) -> Result<Theme> {
        let theme: Theme = serde_json::from_str(json).map_err(|e| Error::BadRequest(format!("This is not a theme: {e}.")))?;
        theme.check()?;
        Ok(theme)
    }

    pub fn to_json(self) -> String {
        serde_json::to_string_pretty(&self).unwrap_or_default()
    }

    /// Refuse a theme that customers cannot read.
    pub fn check(&self) -> Result<()> {
        if self.radius > MAX_RADIUS {
            return Err(Error::BadRequest(format!("The corner radius is 0 to {MAX_RADIUS}.")));
        }
        for (name, p) in [("light", self.light), ("dark", self.dark)] {
            for (ground, c) in [("card", p.card), ("page", p.page)] {
                let ratio = p.text.contrast(c);
                if ratio < 4.5 {
                    return Err(Error::BadRequest(format!(
                        "The text of the {name} theme is hard to read on the {ground}: its contrast is {ratio:.1}, and it must be 4.5 or more."
                    )));
                }
            }
        }
        Ok(())
    }

    /// The colour schemes of the page, for its `color-scheme` meta element.
    pub fn schemes(&self) -> &'static str {
        let name = |p: &Palette| if p.card.is_dark() { "dark" } else { "light" };
        match self.mode {
            Mode::Auto if name(&self.light) != name(&self.dark) => "light dark",
            Mode::Auto | Mode::Light => name(&self.light),
            Mode::Dark => name(&self.dark),
        }
    }

    /// Attributes of the `<html>` element. checkout.css has the rules for them.
    pub fn attributes(&self) -> String {
        format!(
            r#"data-theme="{}" data-card="{}" data-bg="{}" data-font="{}" data-logo="{}" data-logo-size="{}" data-align="{}""#,
            self.mode.as_str(),
            self.card.as_str(),
            self.background.as_str(),
            self.font.as_str(),
            self.logo.as_str(),
            self.logo_size.as_str(),
            self.align.as_str(),
        )
    }

    /// Custom properties for checkout.css. Empty for the default colours and shape, which that file has.
    pub fn css(&self) -> String {
        let d = Theme::default();
        let mut out = String::new();
        if (self.light, self.dark) != (d.light, d.dark) {
            let block = |p: &Palette| {
                let scheme = if p.card.is_dark() { "dark" } else { "light" };
                let tokens: String = p.tokens().iter().map(|(name, c)| format!("--{name}:{c};")).collect();
                format!("{{color-scheme:{scheme};{tokens}}}")
            };
            out += &format!(":root{}\n:root[data-theme=dark]{}\n", block(&self.light), block(&self.dark));
            out += &format!("@media (prefers-color-scheme:dark){{:root[data-theme=auto]{}}}\n", block(&self.dark));
        }
        let mut shape = String::new();
        if self.radius != d.radius {
            shape += &format!("--radius:{}px;", self.radius);
        }
        if self.button == Button::Pill {
            shape += "--r-btn:999px;";
        }
        if self.radius < 8 {
            // Round chips and coins do not fit square corners.
            shape += "--r-chip:var(--radius);--r-coin:var(--radius);";
        }
        if self.qr_accent {
            shape += &format!("--qr:{};", self.light.accent.until(BLACK, WHITE, 7.0));
        }
        if !shape.is_empty() {
            out += &format!(":root{{{shape}}}\n");
        }
        out
    }
}

/// The style sheet of a project: its theme, then its own CSS. Empty for the default look.
pub fn sheet(theme: &Theme, custom: &str) -> String {
    theme.css() + custom
}

/// Short hash of a style sheet for its URL, so browsers can keep the file.
pub fn sheet_hash(sheet: &str) -> String {
    crate::crypto::sha256_hex(sheet.as_bytes())[..16].to_string()
}

/// Refuse custom CSS that is too long or could leave a `<style>` element.
pub fn check_css(css: &str) -> Result<()> {
    if css.len() > MAX_CSS {
        return Err(Error::BadRequest(format!("The CSS has more than {MAX_CSS} characters.")));
    }
    if css.contains("</") {
        return Err(Error::BadRequest("The CSS must not contain `</`.".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours() {
        assert_eq!(Color::parse("#ABC").unwrap().to_string(), "#aabbcc");
        assert_eq!(Color::parse("12ab34").unwrap().to_string(), "#12ab34");
        for bad in ["#12ab3", "red", "", "#12ab34ff", "#12 b34"] {
            assert_eq!(Color::parse(bad), None, "{bad}");
        }
        assert_eq!(BLACK.contrast(BLACK), 1.0);
        assert!((Color::new(0, 0, 0).contrast(WHITE) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn a_default_theme_needs_no_css_and_survives_json() {
        let d = Theme::default();
        assert_eq!(d.css(), "");
        d.check().unwrap();
        assert_eq!(Theme::from_json(&d.to_json()).unwrap(), d);
        assert_eq!(Theme::from_json("{}").unwrap(), d, "every field has a default");
        assert!(Theme::from_json(r##"{"radius": 40}"##).is_err());
        assert!(Theme::from_json(r##"{"colour": "#fff"}"##).unwrap_err().to_string().contains("colour"));
        assert!(Theme::from_json(r##"{"light": {"page":"#fff","card":"#fff","text":"#ccc","accent":"#000"}}"##).is_err());
    }

    #[test]
    fn every_preset_is_readable_in_both_schemes() {
        assert_eq!(presets()[0].theme, Theme::default(), "the first preset is the default");
        for p in presets() {
            p.theme.check().unwrap_or_else(|e| panic!("{}: {e}", p.id));
            for palette in [p.theme.light, p.theme.dark] {
                readable(&palette, &p.id);
            }
        }
    }

    /// The rules that hold for any palette that `check` accepts.
    fn readable(p: &Palette, name: &str) {
        let t: std::collections::HashMap<_, _> = p.tokens().into_iter().collect();
        for (fg, bg, min) in [
            ("muted", "card", 4.5),
            ("muted", "bg", 4.5),
            ("ok", "card", 4.5),
            ("bad", "card", 4.5),
            ("accent-fg", "accent", 4.4),
            ("mark", "card", 3.0),
        ] {
            let ratio = t[fg].contrast(t[bg]);
            assert!(ratio >= min, "{name}: {fg} on {bg} is {ratio:.2}");
        }
    }

    #[test]
    fn derived_colours_stay_readable_for_random_palettes() {
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as u8
        };
        let mut tried = 0;
        while tried < 500 {
            let mut c = || Color::new(next(), next(), next());
            let p = Palette { page: c(), card: c(), text: c(), accent: c() };
            if p.text.contrast(p.card) >= 4.5 && p.text.contrast(p.page) >= 4.5 {
                readable(&p, &format!("{p:?}"));
                tried += 1;
            }
        }
    }

    #[test]
    fn the_website_has_the_same_colour_rules() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/palettes.json");
        let mut palettes: Vec<Palette> = presets().iter().flat_map(|p| [p.theme.light, p.theme.dark]).collect();
        let c = |s| Color::parse(s).unwrap();
        palettes.push(Palette { page: c("#ffff00"), card: c("#ffffff"), text: c("#5a5a5a"), accent: c("#ffff66") });
        palettes.push(Palette { page: c("#000080"), card: c("#000040"), text: c("#c0c0c0"), accent: c("#00003c") });
        let rows: Vec<_> = palettes
            .iter()
            .map(|p| {
                let tokens: serde_json::Map<_, _> = p.tokens().into_iter().map(|(k, v)| (k.into(), v.to_string().into())).collect();
                serde_json::json!({ "palette": p, "tokens": tokens })
            })
            .collect();
        let text = serde_json::to_string_pretty(&rows).unwrap() + "\n";
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            std::fs::write(path, &text).unwrap();
        }
        assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "run with UPDATE_FIXTURES=1, then `pnpm check` in site/");
    }

    #[test]
    fn custom_css_cannot_leave_its_element() {
        check_css(".card{border:0}").unwrap();
        assert!(check_css("</style><script>").is_err());
        assert!(check_css(&"a".repeat(MAX_CSS + 1)).is_err());
    }
}
