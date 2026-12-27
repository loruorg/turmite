// Moves the checkout in the page from state to state, and applies the branding controls.

/** Demo rates of the server (`turmite serve --demo`), USD per coin. */
const USD: Record<string, number> = { BTC: 100_000, XMR: 300, ETH: 4000, POL: 1, BNB: 1000, TRX: 1, SOL: 200, TON: 3 };
const PRICE = 25;

const amountIn = (symbol: string) => {
  const n = PRICE / (USD[symbol] ?? 1);
  return String(Number(n.toFixed(n < 1 ? 6 : 2)));
};

export function startCheckout(section: HTMLElement) {
  const host = section.querySelector<HTMLElement>('[data-checkout-demo]');
  const root = host?.shadowRoot;
  if (!host || !root) return;
  const all = <T extends Element = HTMLElement>(q: string) => [...root.querySelectorAll<T & HTMLElement>(q)];
  let timers: number[] = [];

  const later = (ms: number, run: () => void) => timers.push(window.setTimeout(run, ms));
  const show = (view: string) => {
    timers.forEach(clearTimeout);
    timers = [];
    for (const el of all('[data-view]')) el.hidden = el.dataset.view !== view;
    if (view === 'confirm') {
      const segments = all('[data-view=confirm] .segs i');
      const progress = root.querySelector('[data-progress]')!;
      segments.forEach((s) => (s.className = ''));
      progress.textContent = '0 of 3';
      segments.forEach((s, i) =>
        later(900 + i * 1000, () => {
          s.className = 'on n';
          progress.textContent = `${i + 1} of 3`;
        }),
      );
      later(4200, () => show('paid'));
    }
  };

  // The real page counts down in CSS. Safari does not run that in a shadow root, so a script counts here.
  const clock = root.querySelector('[data-clock]')!;
  let left = 3599;
  setInterval(() => {
    left = left > 0 ? left - 1 : 3599;
    clock.textContent = `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`;
  }, 1000);

  root.addEventListener('click', (e) => {
    const target = (e.target as Element).closest<HTMLElement>('[data-pick], [data-go]');
    if (!target) return;
    e.preventDefault();
    const { pick, network, go } = target.dataset;
    if (pick) {
      const amount = amountIn(pick);
      all('[data-amount]').forEach((el) => (el.textContent = amount));
      all('[data-symbol]').forEach((el) => (el.textContent = pick));
      all('[data-coin-mark]').forEach((el) => el.replaceChildren(target.querySelector('svg')!.cloneNode(true)));
      all('[data-send]').forEach((el) => (el.textContent = `Send ${amount} ${pick} to the address below.`));
      all('[data-network-name]').forEach((el) => (el.textContent = network!));
      show('wait');
    } else if (go) show(go);
    const next = root.querySelector<HTMLElement>('[data-view]:not([hidden]) button');
    if ((e as MouseEvent).detail === 0) next?.focus();
  });

  const form = section.querySelector<HTMLFormElement>('[data-brand]')!;
  form.addEventListener('submit', (e) => e.preventDefault());
  form.addEventListener('input', () => {
    const data = new FormData(form);
    const name = String(data.get('store')).trim() || 'Your shop';
    all('[data-store]').forEach((el) => (el.textContent = name));
    all('[data-initial]').forEach((el) => (el.textContent = [...name][0].toUpperCase()));
    host.dataset.theme = String(data.get('theme'));
    const accent = String(data.get('accent'));
    for (const v of ['--accent-l', '--accent-d']) {
      if (accent) host.style.setProperty(v, accent);
      else host.style.removeProperty(v);
      if (accent) host.style.setProperty(`${v}-fg`, '#ffffff');
      else host.style.removeProperty(`${v}-fg`);
    }
  });
  form.hidden = false;
}
