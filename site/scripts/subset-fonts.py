#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools[woff]==4.60.2", "uharfbuzz==0.51.1"]
# ///
"""Cut Inter and JetBrains Mono for the site and for the binary's dashboard and checkout pages.

Run it by hand from site/ after `pnpm build` (it reads the built pages), and commit what it writes:

  uv run scripts/subset-fonts.py           write the fonts, src/components/Fonts.astro and the @font-face
                                           rules in crates/turmite/assets/{dashboard,checkout}.css
  uv run scripts/subset-fonts.py --check   write nothing; fail when the committed files differ from
                                           what the script makes now

Run it again after content or UI text with a new character (--check fails), a new font weight or
OpenType feature in the CSS (change FAMILIES first), or a new font version (replace the file in
scripts/fonts).

The sources in scripts/fonts are the Fontsource 5.3.0 "latin" files that the site and the binary
served before. Each family keeps all characters of its source (the docs search and the dashboard
show user-typed text) in two files with the same @font-face descriptors:
- core (preloaded on the site): ASCII, the characters that the site or the dashboard and checkout
  templates use, and every character that shapes with one of these (kerning, marks, contextual
  forms). Chrome shapes the text of each file alone, so such a character must stay in the same file.
- ext: the rest, behind unicode-range. It loads only on a page that has one of its characters.
Chrome draws a glyph a little differently in a file that lacks ASCII, so the ext file also has ASCII
outside its unicode-range. The cut keeps the hinting (prep and gasp), the glyph names, the .notdef
outline and the bounding boxes of the source, which macOS Chrome uses when it draws small text.
"""

import html
import io
import re
import sys
import unicodedata
from dataclasses import dataclass
from pathlib import Path

import uharfbuzz as hb
from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

SITE = Path(__file__).resolve().parent.parent
ROOT = SITE.parent
SOURCES = SITE / "scripts/fonts"
DIST = SITE / "dist"
CRATE = ROOT / "crates/turmite"

# Shaping features that browsers apply by default. The subsetter keeps only the ones a font has.
DEFAULT_FEATURES = ["ccmp", "locl", "mark", "mkmk", "kern", "liga", "clig", "calt", "rlig", "rclt", "rvrn", "curs"]
ASCII = set(range(0x20, 0x7F))


@dataclass
class Family:
    name: str  # CSS family name
    slug: str
    source: str
    # The wght range: from the default master up to the last one. Any other cut scales and rounds
    # the outline deltas, and glyphs move by sub-pixels.
    wght: tuple[int, int]
    # Turned on by the CSS on top of DEFAULT_FEATURES. The CSS also asks for cv11, ss01 and ss03,
    # which the sources do not have.
    features: list[str]
    # On the site: the CSS variable, the fonts after the fallback face, the preload of the core, and
    # the metric-adjusted fallback face that the Astro Fonts API made before.
    var: str
    tail: str
    preload: bool
    fallback: str


FAMILIES = [
    # 400 to 700 in CSS; `bolder` (<strong>, <b>) inside 600-700 text gives 900. tabular-nums.
    Family("Inter", "inter", "inter-latin-wght-normal.woff2", (400, 900), ["tnum"],
           "--font-sans", "system-ui,sans-serif", True,
           'src:local("Arial");font-display:swap;font-weight:100 900;font-style:normal;'
           "size-adjust:107.1194%;ascent-override:90.4365%;descent-override:22.518%;line-gap-override:0%;"),
    # 400 to 650 in CSS, 700 for bold code tokens; `bolder` gives 800 (the end of the axis).
    # Preloaded: the docs sidebar and the home page labels draw it in the first view.
    Family("JetBrains Mono", "jetbrains-mono", "jetbrains-mono-latin-wght-normal.woff2", (400, 800), [],
           "--font-mono", "ui-monospace,monospace", True,
           'src:local("Courier New");font-display:swap;font-weight:100 800;font-style:normal;'
           "size-adjust:99.9837%;ascent-override:102.0166%;descent-override:30.0049%;"),
]
# Headings of the site: Inter at its largest optical size, one weight, ASCII. The display cut is drawn
# tighter, so headings need no negative letter spacing. In its own folder: main() cleans src/fonts.
DISPLAY = ("inter-latin-opsz-normal.woff2", {"opsz": 32, "wght": 640}, SITE / "src/fonts/display/inter-display.woff2")
PARTS = ["ext", "core"]  # CSS order: Chrome splits runs differently when the core comes first


def format_ranges(cps) -> str:
    out, start, prev = [], None, None
    for cp in sorted(cps):
        if start is not None and cp == prev + 1:
            prev = cp
            continue
        if start is not None:
            out.append((start, prev))
        start = prev = cp
    if start is not None:
        out.append((start, prev))
    return ",".join(f"U+{a:04X}" if a == b else f"U+{a:04X}-{b:04X}" for a, b in out)


def chars_of(text: str) -> set[int]:
    text = html.unescape(text)
    text += text.upper() + text.lower()  # text-transform
    return {ord(c) for c in text if unicodedata.category(c) not in ("Cc", "Cs")}


def visible_text(doc: str) -> str:
    """Text nodes, form values and placeholders, and CSS `content`, without scripts and styles."""
    parts = re.findall(r"""content:\s*(["'])(.*?)\1""", doc)
    parts = [p[1] for p in parts]
    parts += re.findall(r'\b(?:placeholder|value)="([^"]*)"', doc)
    doc = re.sub(r"<(script|style)\b[^>]*>.*?</\1>", " ", doc, flags=re.S)
    return " ".join(parts) + re.sub(r"<[^>]+>", " ", doc)


def site_chars() -> set[int]:
    """The built pages, the client scripts (search results, labels) and the ellipsis of
    text-overflow."""
    pages = [p for p in DIST.rglob("*.html") if "fixture" not in p.name and "fixture" not in p.parent.name]
    if not pages:
        sys.exit(f"no pages in {DIST}: run `pnpm build` first")
    text = [visible_text(p.read_text(encoding="utf-8")) for p in pages]
    for p in (DIST / "_astro").rglob("*"):
        if p.suffix in (".js", ".css"):
            text.append(p.read_text(encoding="utf-8"))
    return chars_of(" ".join(text)) | {0x2026}


def crate_chars() -> set[int]:
    """The dashboard and checkout templates, the UI strings in the Rust code and dashboard.js, and the
    ellipsis of text-overflow."""
    text = [visible_text(p.read_text(encoding="utf-8")) for p in (CRATE / "templates").rglob("*.html")]
    text += [(CRATE / "assets" / n).read_text(encoding="utf-8") for n in ("dashboard.js", "dashboard.css", "checkout.css")]
    for p in (CRATE / "src/http").rglob("*.rs"):
        code = "\n".join(l for l in p.read_text(encoding="utf-8").splitlines() if not l.strip().startswith("//"))
        text += re.findall(r'"((?:[^"\\]|\\.)*)"', code)
    return chars_of(" ".join(text)) | {0x2026}


class Shaper:
    """Finds pairs of characters that shape together: kerning, mark positions, contextual forms."""

    def __init__(self, path: Path, weights, features):
        # HarfBuzz does not read WOFF2.
        font = TTFont(path)
        font.flavor = None
        buf = io.BytesIO()
        font.save(buf)
        face = hb.Face(hb.Blob(buf.getvalue()))
        if face.glyph_count != len(font.getGlyphOrder()):
            sys.exit(f"HarfBuzz cannot read {path.name}")
        self.fonts = []
        for w in weights:
            font = hb.Font(face)
            font.set_variations({"wght": w})
            self.fonts.append(font)
        self.feature_sets = [{}] + [{f: True} for f in features]
        self.cache = {}

    def shape(self, i, j, text):
        buf = hb.Buffer()
        buf.add_str(text)
        buf.guess_segment_properties()
        hb.shape(self.fonts[i], buf, self.feature_sets[j])
        return tuple((g.codepoint, p.x_advance, p.x_offset, p.y_offset) for g, p in zip(buf.glyph_infos, buf.glyph_positions))

    def one(self, i, j, c):
        if (i, j, c) not in self.cache:
            self.cache[i, j, c] = self.shape(i, j, chr(c))
        return self.cache[i, j, c]

    def interact(self, a: int, b: int) -> bool:
        return any(
            self.shape(i, j, chr(a) + chr(b)) != self.one(i, j, a) + self.one(i, j, b)
            for i in range(len(self.fonts))
            for j in range(len(self.feature_sets))
        )


def shaping_pairs(fam: Family, cover: set[int]) -> list[tuple[int, int]]:
    """Pairs of characters that must stay in one file."""
    lo, hi = fam.wght
    shaper = Shaper(SOURCES / fam.source, [lo, (lo + hi) / 2, hi], fam.features)

    def counts(a, b):
        # A combining mark follows a letter with no accent: NFC text has the accented letter, and NFD
        # text has the base letter and the marks.
        return unicodedata.category(chr(b)) != "Mn" or chr(a).isascii() or unicodedata.category(chr(a)) == "Mn"

    chars = sorted(cover)
    pairs = [(a, b) for a in chars for b in chars if a < b and ((counts(a, b) and shaper.interact(a, b)) or (counts(b, a) and shaper.interact(b, a)))]
    # The shaper composes a letter and a combining mark when the file that draws them has the
    # accented letter, so an accented letter stays with its letter and mark.
    for c in chars:
        d = unicodedata.decomposition(chr(c))
        if d and not d.startswith("<"):
            pairs += [(c, int(p, 16)) for p in d.split() if int(p, 16) in cover]
    return pairs


def plan(cover: set[int], used: set[int], pairs) -> dict[str, set[int]]:
    """Which characters go into which file. Spaces and control characters cost no outline and must
    not load the ext file."""
    core = {c for c in cover if c in ASCII or c in used or unicodedata.category(chr(c)) in ("Cc", "Cf", "Zs")}
    changed = True
    while changed:
        changed = False
        for a, b in pairs:
            if (a in core) != (b in core):
                core |= {a, b}
                changed = True
    return {"ext": cover - core, "core": core}


def instance(fam: Family) -> TTFont:
    """The source with its wght axis cut to fam.wght. The instancer rounds the deltas again, which
    moves some points by 0.5 units, so the source deltas above the default stay as they are."""
    font = TTFont(SOURCES / fam.source, recalcTimestamp=False, recalcBBoxes=False)
    axis = next(a for a in font["fvar"].axes if a.axisTag == "wght")
    if fam.wght != (axis.defaultValue, axis.maxValue):
        sys.exit(f"{fam.slug}: only a cut from the default master up keeps every glyph as it is")
    cut = instancer.instantiateVariableFont(TTFont(SOURCES / fam.source, recalcTimestamp=False, recalcBBoxes=False), {"wght": fam.wght})
    for name, variations in font["gvar"].variations.items():
        cut["gvar"].variations[name] = [tv for tv in variations if tv.axes["wght"][1] > 0]
    buf = io.BytesIO()
    cut.save(buf)
    cut = TTFont(io.BytesIO(buf.getvalue()), recalcTimestamp=False, recalcBBoxes=False)
    # The cut must not change a glyph: compare outlines and advances in steps of 25.
    glyphs = set(font.getGlyphOrder())
    for w in range(fam.wght[0], fam.wght[1] + 1, 25):
        a, b = font.getGlyphSet(location={"wght": w}), cut.getGlyphSet(location={"wght": w})
        for g in glyphs:
            pa, pb = DecomposingRecordingPen(a), DecomposingRecordingPen(b)
            a[g].draw(pa)
            b[g].draw(pb)
            if pa.value != pb.value or a[g].width != b[g].width:
                sys.exit(f"{fam.slug}: the wght cut changes {g} at {w}")
    return cut


def cut(fam: Family, base: TTFont, chars: set[int]) -> bytes:
    buf = io.BytesIO()
    base.save(buf)
    font = TTFont(io.BytesIO(buf.getvalue()), recalcTimestamp=False, recalcBBoxes=False)
    options = subset.Options()
    options.layout_features = DEFAULT_FEATURES + fam.features
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    options.glyph_names = True
    options.notdef_outline = True
    options.recalc_bounds = False
    sub = subset.Subsetter(options)
    sub.populate(unicodes=chars)
    sub.subset(font)
    # Named instances and STAT serve font menus only.
    font["fvar"].instances = []
    if "STAT" in font:
        del font["STAT"]
    keep = set(options.name_IDs) | {a.axisNameID for a in font["fvar"].axes}
    font["name"].names = [n for n in font["name"].names if n.nameID in keep]
    font.flavor = "woff2"
    out = io.BytesIO()
    font.save(out)
    return out.getvalue()


def face_rules(fam: Family, ranges: dict[str, str], url) -> list[str]:
    return [
        f'@font-face{{font-family:"{fam.name}";src:url({url(part)}) format("woff2");font-display:swap;'
        f"font-weight:{fam.wght[0]} {fam.wght[1]};font-style:normal;unicode-range:{ranges[part]}}}"
        for part in PARTS
    ]


def js_name(fam: Family, part: str) -> str:
    words = f"{fam.slug}-{part}".split("-")
    return words[0] + "".join(w.title() for w in words[1:])


def site_component(ranges: dict) -> str:
    """The <head> part that the Astro Fonts API made before: an inline style per family and the
    preload. Inline and not minified: Vite's CSS minifier rounds the fallback metrics."""
    imports, consts, tags, props = [], [], [], []
    for fam in FAMILIES:
        imports += [f"import {js_name(fam, p)} from '../fonts/{fam.slug}-{p}.woff2?url';" for p in PARTS]
        rules = face_rules(fam, ranges[fam.slug], lambda p: "${" + js_name(fam, p) + "}")
        rules.append(f'@font-face{{font-family:"{fam.name} fallback";{fam.fallback}}}')
        rules.append(f':root{{{fam.var}:"{fam.name}","{fam.name} fallback",{fam.tail};}}')
        var = js_name(fam, "css")
        consts.append(f"const {var} = `{''.join(rules)}`;")
        tags.append(f"<style is:inline set:html={{{var}}} />")
        if fam.preload:
            # A page without this family turns its preload off: <Fonts interPreload={false} />.
            prop = js_name(fam, "preload")
            props.append(prop)
            tags.append(f'{{{prop} && <link rel="preload" href={{{js_name(fam, "core")}}} as="font" type="font/woff2" crossorigin />}}')
    return "\n".join([
        "---",
        "// Made by scripts/subset-fonts.py. Do not edit: change the script and run it again.",
        *imports,
        f"interface Props {{ {' '.join(f'{p}?: boolean;' for p in props)} }}",
        f"const {{ {', '.join(f'{p} = true' for p in props)} }} = Astro.props;",
        *consts, "---", *tags,
    ]) + "\n"


def display_font() -> bytes:
    source, axes, _ = DISPLAY
    font = instancer.instantiateVariableFont(TTFont(SOURCES / source, recalcTimestamp=False), axes)
    options = subset.Options()
    options.layout_features = DEFAULT_FEATURES
    sub = subset.Subsetter(options)
    sub.populate(unicodes=ASCII | {0x2019, 0x2026})
    sub.subset(font)
    font.flavor = "woff2"
    out = io.BytesIO()
    font.save(out)
    return out.getvalue()


def crate_css(css: str, ranges: dict) -> str:
    rules = [r for fam in FAMILIES for r in face_rules(fam, ranges[fam.slug], lambda p: f"fonts/{fam.slug}-{p}.woff2")]
    lines = css.split("\n")
    first = next(i for i, l in enumerate(lines) if l.startswith("@font-face{"))
    last = max(i for i, l in enumerate(lines) if l.startswith("@font-face{"))
    return "\n".join(lines[:first] + rules + lines[last + 1:])


def main():
    check = "--check" in sys.argv
    targets = {
        "site": (SITE / "src/fonts", site_chars()),
        "crate": (CRATE / "assets/fonts", crate_chars()),
    }
    problems, written = [], []
    ranges = {t: {} for t in targets}
    for fam in FAMILIES:
        base = instance(fam)
        cover = set(TTFont(SOURCES / fam.source).getBestCmap())
        pairs = shaping_pairs(fam, cover)
        for t, (out, used) in targets.items():
            files = plan(cover, used & cover, pairs)
            ranges[t][fam.slug] = {}
            for part, cps in files.items():
                path = out / f"{fam.slug}-{part}.woff2"
                want = cps | (ASCII & cover if part == "ext" else set())
                ranges[t][fam.slug][part] = format_ranges(cps)
                data = cut(fam, base, want)
                have = set(TTFont(io.BytesIO(data)).getBestCmap())
                if have != want:
                    sys.exit(f"{path.name}: the cmap is not the planned set: {format_ranges(have ^ want)}")
                if check:
                    if not path.exists() or path.read_bytes() != data:
                        shipped = set(TTFont(path).getBestCmap()) if path.exists() else set()
                        moved = f"add {format_ranges(want - shipped) or '-'}, remove {format_ranges(shipped - want) or '-'}"
                        problems.append(f"{path.relative_to(ROOT)}: {moved}")
                    continue
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
                written.append(path)
                print(f"{path.relative_to(ROOT)}: {len(data)} B, {len(cps)} characters {format_ranges(cps - ASCII) if part == 'core' else ''}")
    display, path = display_font(), DISPLAY[2]
    if check:
        if not path.exists() or path.read_bytes() != display:
            problems.append(f"{path.relative_to(ROOT)} differs")
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(display)
        print(f"{path.relative_to(ROOT)}: {len(display)} B")
    outputs = {SITE / "src/components/Fonts.astro": site_component(ranges["site"])}
    for name in ("dashboard.css", "checkout.css"):
        p = CRATE / "assets" / name
        outputs[p] = crate_css(p.read_text(encoding="utf-8"), ranges["crate"])
    for p, text in outputs.items():
        if check:
            if p.read_text(encoding="utf-8") != text:
                problems.append(f"{p.relative_to(ROOT)} differs")
        else:
            p.write_text(text, encoding="utf-8")
    if check:
        if problems:
            print("The fonts do not fit the content. Run `uv run scripts/subset-fonts.py`:")
            print("\n".join(f"  {p}" for p in problems))
            sys.exit(1)
        print("The fonts fit the content.")
        return
    for out, _ in targets.values():
        for p in out.glob("*.woff2"):
            if p not in written:
                p.unlink()
    print("wrote", ", ".join(str(p.relative_to(ROOT)) for p in outputs))


if __name__ == "__main__":
    main()
