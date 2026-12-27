// The checkout demo: shops with different themes, the controls of the theme, and the steps of a payment.
// It shows one shop after another until the visitor touches it.
import { shops, type Shop } from '../lib/shops';
import { attributes, presets, problem, properties, type Palette, type Theme } from '../lib/theme';
import { whenVisible } from './visible';
import { wipe } from './wipe';

/** Demo rates of the server (`turmite serve --demo`), USD per coin. */
const USD: Record<string, number> = { BTC: 100_000, XMR: 300, ETH: 4000, POL: 1, BNB: 1000, TRX: 1, SOL: 200, TON: 3 };

const amountIn = (symbol: string, price: number) => {
  const n = price / (USD[symbol] ?? 1);
  return String(Number(n.toFixed(n < 1 ? 6 : 2)));
};

const NOTE = 'Paste it in your dashboard, under Settings, Theme.';

export function startCheckout(section: HTMLElement, reduce: boolean) {
  const host = section.querySelector<HTMLElement>('[data-checkout-demo]');
  const root = host?.shadowRoot;
  if (!host || !root) return;
  const all = <T extends Element = HTMLElement>(q: string) => [...root.querySelectorAll<T & HTMLElement>(q)];
  const text = (q: string, value: string) => all(q).forEach((el) => (el.textContent = value));
  const form = section.querySelector<HTMLFormElement>('[data-brand]')!;
  const field = (name: string) => form.elements.namedItem(name) as HTMLInputElement & RadioNodeList;
  const canvas = section.querySelector<HTMLCanvasElement>('[data-wipe]')!;
  const note = section.querySelector<HTMLElement>('[data-note]')!;

  let shop = shops[0];
  let theme: Theme = structuredClone(presets[0].theme);
  let scheme: 'light' | 'dark' = 'light';
  let auto = !reduce;
  let timers: number[] = [];
  const later = (ms: number, run: () => void) => timers.push(window.setTimeout(run, ms));

  // ---- the look ----
  const paint = () => {
    const props = Object.entries(properties(theme, scheme));
    for (const el of [section, host]) {
      for (const [name, value] of props) el.style.setProperty(`--${name}`, value);
      for (const [name, value] of Object.entries(attributes(theme))) el.setAttribute(name, value);
    }
    host.dataset.theme = scheme;
    const where = problem(theme[scheme]);
    note.textContent = where ? `This text is hard to read on the ${where}. The dashboard does not save such a theme.` : NOTE;
  };
  const fill = () => {
    for (const c of ['page', 'card', 'text', 'accent'] as const) field(c).value = theme[scheme][c];
    field('radius').value = String(theme.radius);
    for (const c of ['font', 'background', 'button', 'align'] as const) field(c).value = theme[c];
    field('scheme').value = scheme;
  };
  const logo = (inner: string | HTMLImageElement) => {
    for (const box of all('[data-logo-box]')) {
      box.classList.toggle('logo-initial', inner === '');
      if (inner === '') box.textContent = ([...field('store').value.trim()][0] ?? 'S').toUpperCase();
      else if (typeof inner === 'string') box.innerHTML = `<svg viewBox="0 0 32 32" width="100%" height="100%">${inner}</svg>`;
      else box.replaceChildren(inner.cloneNode());
    }
  };

  // ---- the payment ----
  const pay = (symbol: string, network: string) => {
    const amount = amountIn(symbol, shop.price);
    const mark = root.querySelector(`[data-pick="${symbol}"] svg`)!;
    text('[data-amount]', amount);
    text('[data-symbol]', symbol);
    text('[data-send]', `Send ${amount} ${symbol} to the address below.`);
    text('[data-network-name]', network);
    all('[data-coin-mark]').forEach((el) => el.replaceChildren(mark.cloneNode(true)));
  };
  const show = (view: string) => {
    timers.forEach(clearTimeout);
    timers = [];
    for (const el of all('[data-view]')) el.hidden = el.dataset.view !== view;
    const step = section.querySelector<HTMLInputElement>(`[name=step][value=${view}]`);
    if (step) step.checked = true;
    if (view === 'confirm') {
      const pace = auto ? 600 : 1000;
      const segments = all('[data-view=confirm] .segs i');
      segments.forEach((s) => (s.className = ''));
      text('[data-progress]', '0 of 3');
      segments.forEach((s, i) =>
        later(pace * (i + 0.9), () => {
          s.className = 'on n';
          text('[data-progress]', `${i + 1} of 3`);
        }),
      );
      later(pace * 4.2, () => show('paid'));
    } else if (auto && view === 'wait') later(2200, () => show('confirm'));
    else if (auto && view === 'paid') later(2200, () => open(shops[(shops.indexOf(shop) + 1) % shops.length]));
  };

  // ---- a shop ----
  const open = (next: Shop, from?: { x: number; y: number }) => {
    const preset = presets.find((p) => p.id === next.id)!;
    const nextScheme = preset.theme.mode === 'dark' ? 'dark' : 'light';
    const swap = () => {
      shop = next;
      theme = structuredClone(preset.theme);
      scheme = nextScheme;
      field('shop').value = next.id;
      field('store').value = next.name;
      section.querySelector('[data-host]')!.textContent = next.host;
      text('[data-store]', next.name);
      text('[data-item]', next.item);
      text('[data-price]', `${next.price}.00 USD`);
      logo(next.logo);
      fill();
      paint();
      pay(next.coin, next.network);
      show('wait');
    };
    if (reduce) return swap();
    timers.forEach(clearTimeout);
    timers = [];
    wipe(canvas, preset.theme[nextScheme], from, swap);
  };

  // The real page counts down in CSS. Safari does not run that in a shadow root, so a script counts here.
  let left = 3599;
  setInterval(() => {
    left = left > 0 ? left - 1 : 3599;
    text('[data-clock]', `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`);
  }, 1000);

  // ---- the visitor ----
  let pointer: { x: number; y: number } | undefined;
  const take = () => (auto = false);
  section.addEventListener('pointerdown', (e) => {
    const box = section.getBoundingClientRect();
    pointer = { x: e.clientX - box.left, y: e.clientY - box.top };
    if ((e.target as Element).closest('form, .stage')) take();
  });
  section.addEventListener('keydown', () => ((pointer = undefined), take()));

  root.addEventListener('click', (e) => {
    const target = (e.target as Element).closest<HTMLElement>('[data-pick], [data-go]');
    if (!target) return;
    e.preventDefault();
    const { pick, network, go } = target.dataset;
    if (pick) pay(pick, network!);
    show(pick ? 'wait' : go!);
    // Keep the keyboard in the demo: the button that had the focus is gone.
    if ((e as MouseEvent).detail === 0) root.querySelector<HTMLElement>('[data-view]:not([hidden]) button')?.focus();
  });
  section.addEventListener('change', (e) => {
    const input = e.target as HTMLInputElement;
    if (input.name === 'step') show(input.value);
  });
  form.addEventListener('submit', (e) => e.preventDefault());
  form.addEventListener('input', (e) => {
    take();
    const { name, value, files } = e.target as HTMLInputElement;
    if (name === 'shop') return open(shops.find((s) => s.id === value)!, pointer);
    if (files?.[0]) {
      const img = new Image();
      img.alt = '';
      img.src = URL.createObjectURL(files[0]);
      return logo(img);
    }
    if (name === 'store') {
      text('[data-store]', value.trim() || 'Your shop');
      if (root.querySelector('.logo-initial')) logo('');
      return;
    }
    if (name === 'scheme') {
      scheme = value as typeof scheme;
      // A theme for one scheme becomes a theme for the other one.
      if (theme.mode !== 'auto') theme.mode = scheme;
      fill();
    } else if (name === 'radius') theme.radius = Number(value);
    else if (name in theme.light) theme[scheme][name as keyof Palette] = value;
    else if (name === 'font' || name === 'background' || name === 'button' || name === 'align') theme[name] = value;
    paint();
  });
  const copy = section.querySelector<HTMLButtonElement>('[data-copy-theme]')!;
  copy.addEventListener('click', async () => {
    await navigator.clipboard.writeText(JSON.stringify(theme, null, 2));
    copy.textContent = 'Copied';
    window.setTimeout(() => (copy.textContent = 'Copy this theme'), 1600);
  });

  form.hidden = false;
  section.querySelector<HTMLElement>('[data-stage-top]')!.hidden = false;
  fill();
  paint();
  whenVisible(section.querySelector('.stage')!, (on) => {
    if (!auto) return;
    if (on) show('wait');
    else timers.forEach(clearTimeout);
  });
}
