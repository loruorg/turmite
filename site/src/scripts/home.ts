// Home page behaviour. The page reads and works without it.
import { startAnt } from './ant2d';
import { startCheckout } from './checkout-demo';
import { playScene } from './scenes';
import { blocksAt, createStage, type Stage } from './stage';

const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
const clamp = (n: number, a: number, b: number) => Math.min(b, Math.max(a, n));

/** Calls back when the element enters or leaves the screen, or the tab is hidden. */
function whenVisible(el: Element, cb: (visible: boolean) => void) {
  let visible = false;
  const update = () => cb(visible && document.visibilityState === 'visible');
  new IntersectionObserver(([e]) => {
    visible = e.isIntersecting;
    update();
  }).observe(el);
  document.addEventListener('visibilitychange', update);
}

// The story: the scroll position moves 512 cells through six pictures.
const story = document.querySelector<HTMLElement>('[data-story]');
const box = story?.querySelector<HTMLElement>('[data-stage]');
const canvas = box?.querySelector('canvas');
let stage: Stage | null = null;

if (story && box && canvas && !reduce) {
  const steps = [...story.querySelectorAll<HTMLElement>('[data-step]')];
  const status = box.querySelector<HTMLElement>('[data-status]')!;
  const statusText = box.querySelector<HTMLElement>('[data-status-text]')!;
  const hook = box.querySelector<HTMLElement>('[data-hook]')!;

  const label = (p: number): string => {
    if (p < 0.6 || p > 4.35 || (p > 2.6 && p < 3.75)) return '';
    if (p < 1.12) return '"payment_status": "waiting"';
    if (p < 2.6) {
      const n = blocksAt(p);
      return n < 8 ? `${n} of 8 confirmations` : '"payment_status": "finished"';
    }
    return '25 USDC in, 25 USDC out';
  };
  let shown = '';
  stage = createStage(canvas, (p) => {
    const text = label(p);
    if (text !== shown) {
      shown = text;
      if (text) statusText.textContent = text;
      status.classList.toggle('on', text !== '');
    }
    hook.classList.toggle('on', p > 2.75 && p < 3.25);
  });

  if (!stage) {
    story.classList.add('no-stage');
  } else {
    story.classList.add('is-live');
    let centres: number[] = [];
    const wide = matchMedia('(min-width: 861px)');
    const measure = () => {
      centres = steps.map((s) => {
        const r = s.getBoundingClientRect();
        // On a phone the text under the stage counts, on a wide screen the middle of the step.
        return r.top + scrollY + (wide.matches ? r.height / 2 : s.firstElementChild!.clientHeight / 2 + parseFloat(getComputedStyle(s).paddingTop));
      });
    };
    const seek = () => {
      const y = scrollY + innerHeight * (wide.matches ? 0.5 : 0.72);
      let i = 0;
      while (i < centres.length - 1 && y > centres[i + 1]) i++;
      const next = centres[i + 1];
      const f = next === undefined ? 0 : clamp((y - centres[i]) / (next - centres[i]), 0, 1);
      // Each picture holds while its text is in the middle.
      const hold = 0.18;
      const g = clamp((f - hold) / (1 - 2 * hold), 0, 1);
      stage!.seek(i + g * g * (3 - 2 * g));
    };
    measure();
    seek();
    addEventListener('scroll', seek, { passive: true });
    new ResizeObserver(() => {
      measure();
      seek();
    }).observe(document.body);
    whenVisible(box, (on) => stage!.setActive(on));
  }
}

// The fee: how many of the 512 cells, and how much money in a year.
const fee = document.querySelector<HTMLFormElement>('[data-fee]');
if (fee) {
  const rate = fee.querySelector<HTMLInputElement>('#fee-rate')!;
  const volume = fee.querySelector<HTMLInputElement>('#fee-volume')!;
  const out = (name: string) => fee.querySelector<HTMLElement>(`[data-fee-${name}]`)!;
  const money = new Intl.NumberFormat('en-US', { maximumFractionDigits: 0 });
  // 1,000 to 1,000,000 USD on a log scale, rounded to two digits. The middle is about 50,000.
  const usd = (v: number) => {
    const raw = 1000 * Math.pow(1000, Math.pow(v / 100, 0.82));
    const unit = Math.pow(10, Math.floor(Math.log10(raw)) - 1);
    return Math.round(raw / unit) * unit;
  };
  const update = () => {
    const percent = Number(rate.value);
    const month = usd(Number(volume.value));
    const cells = Math.round((percent / 100) * 512);
    out('rate').textContent = `${percent}%`;
    out('volume').textContent = `${money.format(month)} USD`;
    out('year').textContent = `${money.format((month * 12 * percent) / 100)} USD`;
    out('cells').textContent = `${cells} of 512 cells`;
    rate.style.setProperty('--at', `${(percent / 3) * 100}%`);
    volume.style.setProperty('--at', `${volume.value}%`);
    stage?.setFee(cells);
  };
  fee.addEventListener('input', update);
  fee.addEventListener('submit', (e) => e.preventDefault());
  update();
}

if (!reduce) {
  for (const el of document.querySelectorAll<HTMLElement>('[data-scene]')) whenVisible(el, playScene(el));
  // One-time motion: it starts when the element is well inside the screen.
  const once = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        e.target.classList.add('play');
        once.unobserve(e.target);
      }
    },
    { rootMargin: '0px 0px -25% 0px' },
  );
  for (const el of document.querySelectorAll('[data-play]')) {
    el.classList.add('ready');
    once.observe(el);
  }
}

const checkout = document.querySelector<HTMLElement>('[data-checkout]');
if (checkout) startCheckout(checkout);

// The last section: the install output prints once, and a turmite walks behind the text.
const install = document.querySelector<HTMLElement>('#install');
const ground = install?.querySelector<HTMLCanvasElement>('[data-ant]');
if (install && ground) {
  const ant = startAnt(ground, { still: reduce, cell: 10, color: '#1f1f1f' });
  whenVisible(install, (on) => {
    ant.setActive(on);
    if (on) install.classList.add('play');
  });
}

// Copy buttons for commands.
for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-copy]')) {
  btn.hidden = false;
  btn.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(btn.dataset.copy!);
      btn.dataset.done = '';
      window.setTimeout(() => delete btn.dataset.done, 1600);
    } catch {
      // Clipboard not available: the text stays selectable.
    }
  });
}
