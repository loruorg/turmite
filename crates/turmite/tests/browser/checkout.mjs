// A customer with JavaScript off pays through every state of the checkout.
// tests/browser.rs starts the server and this script. For a change on the server, the script
// writes `> command` and waits for a line with the answer.
import assert from 'node:assert/strict';
import { createInterface } from 'node:readline';
import { chromium } from 'playwright';

const BASE = process.argv[2];
const SHOTS = process.argv[3];
const answers = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
const server = async (command) => {
  console.log(`> ${command}`);
  const { value } = await answers.next();
  assert.ok(value?.startsWith('ok'), `${command}: ${value}`);
  return value.slice(3);
};

const browser = await chromium.launch();
const scripts = [];
const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
context.on('request', (r) => r.resourceType() === 'script' && scripts.push(r.url()));
context.on('request', (r) => !r.url().startsWith(BASE) && scripts.push(`outside request: ${r.url()}`));
const page = await context.newPage();
const card = page.locator('.card');
const frame = page.frameLocator('iframe.frame');
let shot = 0;

/** The status frame reaches a state by itself: the page is not loaded again. */
async function state(title, detail) {
  await frame.locator('.ttl', { hasText: title }).waitFor({ timeout: 15_000 });
  if (detail) await frame.locator('.st', { hasText: detail }).waitFor({ timeout: 15_000 });
  await done(title);
}

/** No page scrolls sideways or has a script, and the status box shows all of its text. */
async function done(name) {
  assert.equal(await page.locator('script').count(), 0, `${name}: script`);
  const wide = await page.locator('.shell').boundingBox();
  assert.ok(wide.x >= 0 && wide.x + wide.width <= 390, `${name}: the page is too wide`);
  if (await page.locator('iframe.frame').count()) {
    const box = await frame.locator('.st').boundingBox();
    const text = await frame.locator('.txt').boundingBox();
    assert.ok(text.y >= box.y && text.y + text.height <= box.y + box.height && text.width > 100, `${name}: the status box cuts its text`);
    for (const b of await frame.locator('.btn').all()) {
      const { x, width } = await b.boundingBox();
      assert.ok(x + width <= box.x + box.width, `${name}: the status box cuts a button`);
    }
  }
  if (SHOTS) {
    await page.waitForTimeout(1500);
    await page.screenshot({ path: `${SHOTS}/${String(++shot).padStart(2, '0')}-${name.replace(/\W+/g, '-')}.png`, fullPage: true });
  }
}

async function choose(coin) {
  await page.locator(`button[name=currency][value=${coin}]`).click();
  await page.waitForURL(/\/(pay|x)\//);
}

const url = async (command) => BASE + (await server(command));

// Invoice, coin, waiting, deposit seen, each confirmation, paid.
await page.goto(await url('invoice'));
await done('invoice');
await choose('btc');
await state('Waiting for payment');
await card.getByText('Cancel and return to').waitFor();
await page.locator('.qr-code svg').waitFor();
const first = page.url();
await server(`deposit ${first} 1 0`);
await state('Payment received', '0 of 2');
await server(`confirm ${first} 1`);
await state('Payment received', '1 of 2');
await server(`confirm ${first} 2`);
await state('Paid', 'Return to');
await frame.getByRole('link', { name: 'Done' }).click();
await card.getByText('Amount paid').waitFor();
await state('Paid');
for (const gone of ['Cancel', 'Address', 'Open in wallet', 'Choose another coin']) {
  assert.equal(await card.getByText(gone).count(), 0, `the paid page still shows "${gone}"`);
}
assert.equal(await frame.getByRole('link', { name: /Return to/ }).getAttribute('href'), 'https://shop.example/thanks');

// The invoice link now leads to the paid page.
await page.goto(await url('invoice-again'));
assert.equal(page.url(), first);

// A part of the money, then the rest.
await page.goto(await url('invoice'));
await choose('usdttrc20');
await state('Waiting for payment');
await server(`deposit ${page.url()} 0.4 100`);
await state('Partly paid', 'more to the same address');
await page.goto(page.url());
await card.getByText('Left to pay').waitFor();
assert.equal(await card.getByText('Cancel').count(), 0, 'a partly paid page has no cancel link');
await server(`deposit ${page.url()} 0.6 100`);
await state('Paid');

// The time runs out. The customer starts again from the same page.
await page.goto(await url('invoice'));
await choose('eth');
await state('Waiting for payment');
await server(`expire ${page.url()}`);
await state('Expired', 'Do not send funds');
await frame.getByRole('link', { name: 'Start again' }).click();
await page.waitForURL(/\/i\//);
await choose('sol');
await state('Waiting for payment');

// Another coin through the exchange.
await page.goto(await url('invoice'));
await choose('any');
await done('exchange coins');
await page.getByRole('searchbox').fill('nothing like this');
await page.getByRole('button', { name: 'Search' }).click();
await page.getByText('No coin found').waitFor();
await page.getByRole('searchbox').fill('monero');
await page.getByRole('button', { name: 'Search' }).click();
await page.getByRole('link', { name: /Monero/ }).click();
await done('exchange refund');
await page.locator('input[name=refund]').fill('not an address');
await page.getByRole('button', { name: 'Get the deposit address' }).click();
await page.getByRole('alert').waitFor();
await done('exchange error');
await page.locator('input[name=refund]').fill('4'.repeat(95));
await page.getByRole('button', { name: 'Get the deposit address' }).click();
await card.getByText('Send exactly').waitFor();
await state('Waiting for your XMR');
const swap = page.url();
for (const [status, title] of [
  ['confirming', 'The exchange received your XMR'],
  ['sending', 'The exchange is sending'],
  ['finished', 'The exchange sent the coins'],
]) {
  await server(`swap ${swap} ${status}`);
  await state(title);
}
await server(`deposit ${swap} 1 100`);
await state('Paid');
for (const [status, title] of [['expired', 'The swap expired'], ['failed', 'The swap failed'], ['refunded', 'The swap was refunded']]) {
  await page.goto(await url('swap'));
  await server(`swap ${page.url()} ${status}`);
  await state(title, 'Try again');
}
await frame.getByRole('link', { name: 'Try again' }).click();
await page.getByRole('searchbox').waitFor();

// Errors.
for (const [command, text] of [
  ['bad-link', 'This payment link does not exist'],
  ['bad-path', 'This payment link does not exist'],
  ['expired-invoice', 'This invoice expired'],
  ['closed-swap', 'Paying with another coin is not open'],
]) {
  await page.goto(await url(command));
  await page.getByText(text).waitFor();
  await done(command);
}
await page.goto(await url('invoice'));
await choose('btc');
await state('Waiting for payment');
await server('busy on');
await frame.getByText('The status is not available now').waitFor({ timeout: 15_000 });
await done('busy frame');
await page.goto(page.url());
await page.getByText('Try again in a minute').waitFor();
await done('busy page');
await server('busy off');
await page.goto(page.url());
await state('Waiting for payment');

assert.deepEqual(scripts, []);
await browser.close();
console.log('done');
process.exit(0);
