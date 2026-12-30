---
title: Checkout theme
seoTitle: 'Crypto checkout theme: colours, logo and CSS'
description: Set the colours, corners, font, background and logo of the payment pages, copy a theme between projects, and add your own CSS.
sidebarTitle: Checkout theme
---

Each project has its own theme. Open **Settings → Theme**. You need the `project_admin` role. The preview on the right shows each change at once. Customers see the change after you click **Save theme**.

To try themes without an install, use the [demo on the home page](/#checkout). **Copy this theme** gives you JSON for [the theme of your project](#copy-a-theme).

## Choose a theme

1. Under **Start from a theme**, click a theme. It fills the form and saves nothing.
2. Change the values in the form.
3. In the preview, look at **Coins**, **Waiting**, **Confirming**, **Paid** and **Expired**, in **Light** and in **Dark**.
4. Click **Save theme**.

| Setting | Effect |
|---|---|
| **Scheme** | **Auto** follows the customer's system. **Light** and **Dark** show one palette to everyone |
| **Page**, **Card**, **Text**, **Accent** | The four colours of each palette. See [Colours](#colours) |
| **Corners** | The corner radius of the card, 0 to 28 pixels. The boxes, the fields and the buttons follow it. Below 8 pixels, the coins and the coin buttons are square too |
| **Font** | **Inter** comes from your server. **System**, **Rounded** and **Serif** use fonts of the customer's device. **Mono** is JetBrains Mono, from your server |
| **Background** | The page behind the card: **Plain**, **Dots**, **Grid** or **Glow**. Glow uses the accent colour |
| **Card** | **Outline**, **Shadow** or **Flat** |
| **Buttons** | **Match** follows the corners. **Pill** is fully round |
| **Header** | The logo, the store name and the amount on the left or in the centre |
| **Logo shape** | **Badge** is a square with your corners. **Circle** is round. **Wide** shows the full image without the store name, for a logo that has the name in it |
| **Logo size** | 32, 44 or 60 pixels high |
| **QR code in the accent colour** | Turmite darkens the accent until the code has enough contrast to scan. The ground stays white |
| **Show "Payments by Turmite"** | The line at the foot of the page and the Turmite mark in the status grid. See [A checkout with your brand only](/docs/checkout/#a-checkout-with-your-brand-only) |

## Colours

You set four colours for the light palette and four for the dark palette. Enter a hex value such as `#1d4ed8`, or use the picker. Turmite makes the greys, the lines and the fields from **Card** and **Text**.

Turmite keeps the page readable:

- It does not save a theme when **Text** has a contrast below 4.5 on **Card** or on **Page**. The message shows the contrast.
- The text on a button is black or white, whichever is easier to read on **Accent**.
- When **Accent** is almost the same as **Card**, buttons, lines and the countdown get a stronger shade of it.

Green for paid and red for failed do not change with the accent. On some cards, Turmite moves them nearer to the text colour so that they stay readable.

## Logo

The logo has its own form on the same tab.

- Use PNG, JPEG or WebP, at most 2 MB and 8192 pixels on each side. SVG is refused.
- Turmite scales the image to fit 512 x 512 pixels and stores it as PNG.
- With an image URL, Turmite downloads the image once. The customer's browser loads the logo from Turmite, not from your site.
- The browser tab shows the logo too.
- Without a logo, the page shows the first letter of the project name on the accent colour.

## Copy a theme

**Theme as JSON** shows the saved theme. To use it in another project, click **Copy**, open the other project, paste the text in the same box and click **Save JSON**. The logo and the custom CSS are not in the JSON.

```json
{
  "mode": "auto",
  "light": { "page": "#efe4d6", "card": "#fbf6ef", "text": "#2b1a10", "accent": "#9a4a1c" },
  "dark": { "page": "#1a110b", "card": "#26190f", "text": "#f6e9da", "accent": "#e79a5c" },
  "radius": 24,
  "button": "pill",
  "card": "flat",
  "background": "plain",
  "font": "serif",
  "logo": "circle",
  "logo_size": "medium",
  "align": "center",
  "qr_accent": true,
  "credit": true
}
```

A field that you leave out gets its default. An unknown field is an error.

## Custom CSS

Your rules load after the theme, on each payment page and in the status frame. At most 20,000 characters.

Saving needs a two-factor code, because CSS can hide or replace what a customer reads. The audit log keeps the full text of each change.

Change a variable first. It changes every element that uses it:

```css
:root {
  --r-btn: 6px;
}
.btn {
  text-transform: uppercase;
}
```

| Variable | Use |
|---|---|
| `--bg`, `--card`, `--fg` | Page, card and text |
| `--fg-2`, `--muted`, `--faint` | Weaker text |
| `--line`, `--line-2` | Lines |
| `--well`, `--well-2` | Fields, notes and the status box |
| `--accent`, `--accent-fg` | Buttons and the text on them |
| `--mark` | Accent for lines, rings and progress |
| `--ok`, `--bad` | Paid and failed |
| `--qr` | The dark cells of the QR code |
| `--radius`, `--r-btn`, `--r-chip`, `--r-coin` | Corners of the card, the buttons, the coin buttons and the coins |
| `--sans`, `--mono` | Fonts |
| `--logo` | Height of the logo |

| Class | Element |
|---|---|
| `.page`, `.shell`, `.card` | The page, its column and the card |
| `.store`, `.logo`, `.store-name` | The header |
| `.amt`, `.fiat` | The amount and the line below it |
| `.chip` | A coin button |
| `.st`, `.ttl`, `.dtl` | The status box, its title and its text |
| `.qr-code`, `.addr`, `.warn` | The QR code, the address and the network warning |
| `.btn`, `.note`, `.foot` | Buttons, your message and the foot of the page |

- For the dark palette, start a rule with `:root[data-theme=dark]`, and repeat it for `:root[data-theme=auto]` in `@media (prefers-color-scheme: dark)`.
- Fonts and images from other servers do not load. The [content security policy](/docs/checkout/#security) stops them. Use a `data:` URL for a small image. A `data:` URL does not work for a font.
- The variables stay the same between releases. A class can change in a new version. Look at the preview after each [upgrade](/docs/upgrades/).
- Do not hide the address, the network or the warning. A customer who sends coins on another network loses them.

To remove the CSS, save an empty box.
