// The invoice tool: copies the form into the preview, adds the QR code and prints the preview.
import { addressOnly, coinLabel, coins, isAddress, paymentLink, toUnits } from '../../lib/tools/payment-link';
import { qrSvg } from '../../lib/tools/qr-svg';

const form = document.querySelector<HTMLFormElement>('[data-invoice]')!;
const sheet = document.querySelector<HTMLElement>('[data-sheet]')!;
const error = form.querySelector<HTMLElement>('[data-error]')!;
const field = (id: string) => form.querySelector<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>(`#${id}`)!;

/** "Logo design, 400" is a line with a price. The last comma separates the price. */
function readItems(text: string): { name: string; price: number | undefined }[] {
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const m = line.match(/^(.*),\s*(\d+(?:\.\d+)?)$/);
      return m ? { name: m[1].trim(), price: Number(m[2]) } : { name: line, price: undefined };
    });
}

function update() {
  for (const el of sheet.querySelectorAll<HTMLElement>('[data-from]')) {
    el.textContent = field(el.dataset.from!).value.trim() || el.dataset.empty || '';
  }
  const currency = field('currency').value.trim().toUpperCase() || 'USD';
  const money = (n: number) => `${n.toFixed(2)} ${currency}`;
  const items = readItems(field('items').value);
  sheet.querySelector('[data-items]')!.replaceChildren(
    ...items.map((item) => {
      const tr = document.createElement('tr');
      const name = document.createElement('td');
      const price = document.createElement('td');
      name.textContent = item.name;
      price.textContent = item.price === undefined ? '' : money(item.price);
      tr.append(name, price);
      return tr;
    }),
  );
  sheet.querySelector('[data-total]')!.textContent = money(items.reduce((sum, item) => sum + (item.price ?? 0), 0));

  const coin = coins.find((c) => c.id === field('coin').value)!;
  const address = field('address').value.trim();
  const amount = field('amount').value.trim();
  sheet.querySelector('[data-coin]')!.textContent = coinLabel(coin);
  sheet.querySelector('[data-due]')!.textContent = `${amount || '0'} ${coin.symbol}`;
  sheet.querySelector('[data-only]')!.textContent = `Send ${coin.symbol} on ${coin.network} only.`;
  const wrongAddress = address !== '' && !isAddress(coin, address);
  const wrongAmount = amount !== '' && toUnits(amount, coin.decimals) === undefined;
  error.hidden = !wrongAddress && !wrongAmount;
  error.textContent = wrongAddress
    ? `This is not a valid address for ${coinLabel(coin)}. Check the network and copy the address again.`
    : `Enter the amount in coins as a number with a point and at most ${coin.decimals} decimals.`;
  sheet.querySelector('[data-code]')!.innerHTML = address && !wrongAddress && !wrongAmount ? qrSvg(addressOnly(coin) ? address : paymentLink(coin, address, amount)) : '';
}

const date = field('date') as HTMLInputElement;
if (!date.value) date.value = new Date().toISOString().slice(0, 10);
form.addEventListener('input', update);
form.addEventListener('change', update);
form.addEventListener('submit', (e) => {
  e.preventDefault();
  update();
  if (error.hidden) window.print();
});
update();
