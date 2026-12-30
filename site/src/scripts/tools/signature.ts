// The webhook signature tool: computes both signatures and compares them with the received one.
import { sortedSignature, timestampSignature } from '../../lib/tools/signature';

const form = document.querySelector<HTMLFormElement>('[data-signature]')!;
const field = (id: string) => form.querySelector<HTMLInputElement | HTMLTextAreaElement>(`#${id}`)!;
const result = document.querySelector<HTMLElement>('[data-result]')!;
const show = (name: string, text: string) => (result.querySelector(`[data-${name}]`)!.textContent = text);
let run = 0;

async function update() {
  const current = ++run;
  const body = field('body').value;
  const secret = field('secret').value;
  const timestamp = field('timestamp').value.trim();
  const received = field('signature').value.trim().toLowerCase();
  if (!body || !secret) {
    result.hidden = true;
    return;
  }
  const sha512 = await sortedSignature(body, secret).catch(() => undefined);
  const sha256 = timestamp ? await timestampSignature(body, secret, timestamp) : undefined;
  if (current !== run) return;
  show('sha512', sha512 ?? 'The body is not valid JSON.');
  show('sha256', sha256 ?? 'Enter the timestamp to compute it.');
  if (!received) {
    show('verdict', 'Paste the signature that you received to compare it.');
    show('detail', '');
  } else if (received === sha512 || received === sha256) {
    show('verdict', 'The signature matches.');
    show('detail', received === sha512 ? 'It is the HMAC-SHA512 of the key-sorted JSON.' : 'It is the HMAC-SHA256 of the timestamp and the raw body.');
  } else {
    show('verdict', 'The signature does not match.');
    show('detail', secret !== secret.trim() ? 'The secret has a space at its start or end. Remove it and try again.' : 'Check that this is the raw body before any parsing, and that the secret belongs to the same project.');
  }
  result.hidden = false;
}

form.addEventListener('input', () => void update());
form.addEventListener('submit', (e) => e.preventDefault());
form.querySelector('[data-example]')!.addEventListener('click', async () => {
  const body = '{"payment_id":5524759814,"payment_status":"finished","order_id":"ORDER-1001","price_amount":25,"price_currency":"usd","pay_amount":0.00041235,"pay_currency":"btc"}';
  field('body').value = body;
  field('secret').value = 'example-secret';
  field('timestamp').value = '';
  field('signature').value = await sortedSignature(body, 'example-secret');
  await update();
});
