// The QR code tool: checks the address and draws the code while the user types.
import { addressOnly, coinLabel, coins, isAddress, paymentLink, toUnits } from '../../lib/tools/payment-link';
import { qrSvg } from '../../lib/tools/qr-svg';

const form = document.querySelector<HTMLFormElement>('[data-qr]')!;
const coinInput = form.querySelector<HTMLSelectElement>('#coin')!;
const amount = form.querySelector<HTMLInputElement>('#amount')!;
const address = form.querySelector<HTMLInputElement>('#address')!;
const holds = form.elements.namedItem('holds') as RadioNodeList;
const error = form.querySelector<HTMLElement>('[data-error]')!;
const result = document.querySelector<HTMLElement>('[data-result]')!;
const download = result.querySelector<HTMLAnchorElement>('[data-download]')!;
const copy = result.querySelector<HTMLButtonElement>('[data-copy-link]')!;
let text = '';

function problem(): string | undefined {
  const coin = coins.find((c) => c.id === coinInput.value)!;
  if (!isAddress(coin, address.value.trim())) return `This is not a valid address for ${coinLabel(coin)}. Check the network and copy the address again.`;
  if (amount.value.trim() && toUnits(amount.value, coin.decimals) === undefined) return `Enter the amount as a number with a point and at most ${coin.decimals} decimals.`;
  return undefined;
}

function update() {
  result.hidden = true;
  error.hidden = true;
  if (!address.value.trim()) return;
  const message = problem();
  if (message) {
    error.textContent = message;
    error.hidden = false;
    return;
  }
  const coin = coins.find((c) => c.id === coinInput.value)!;
  text = holds.value === 'address' ? address.value.trim() : paymentLink(coin, address.value.trim(), amount.value);
  const svg = qrSvg(text);
  result.querySelector('[data-code]')!.innerHTML = svg;
  result.querySelector('[data-text]')!.textContent = text;
  result.querySelector('[data-warning]')!.textContent = `Send ${coin.symbol} on ${coin.network} only. Scan the code with your own wallet before you print or publish it.`;
  URL.revokeObjectURL(download.href);
  download.href = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
  result.hidden = false;
}

coinInput.addEventListener('change', () => {
  holds.value = addressOnly(coins.find((c) => c.id === coinInput.value)!) ? 'address' : 'link';
});
form.addEventListener('input', update);
form.addEventListener('change', update);
form.addEventListener('submit', (e) => e.preventDefault());
copy.addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText(text);
    copy.textContent = 'Copied';
  } catch {
    copy.textContent = 'Select the text and copy it';
  }
  window.setTimeout(() => (copy.textContent = 'Copy the text'), 1600);
});
