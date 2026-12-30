// Tests the logic of the free tools with known values. `pnpm check` runs it.
import assert from 'node:assert/strict';
import { createHmac } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { KeyError, readAccountKey } from '../src/lib/tools/bitcoin-keys.ts';
import { coins, isAddress, paymentLink, toUnits } from '../src/lib/tools/payment-link.ts';
import { qrSvg } from '../src/lib/tools/qr-svg.ts';
import { sortedSignature, timestampSignature } from '../src/lib/tools/signature.ts';

// The test vectors of BIP84 and BIP49.
const zpub = 'zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs';
const account = readAccountKey(` ${zpub}\n`);
assert.equal(account.type, 'segwit');
assert.deepEqual(
  account.addresses('segwit', 2).map((a) => a.address),
  ['bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu', 'bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g'],
);
const xpub = account.forms.find((f) => f.prefix === 'xpub')!.key;
assert.ok(xpub.startsWith('xpub'));
assert.equal(readAccountKey(xpub).forms.find((f) => f.prefix === 'zpub')!.key, zpub);
const upub = 'upub5EFU65HtV5TeiSHmZZm7FUffBGy8UKeqp7vw43jYbvZPpoVsgU93oac7Wk3u6moKegAEWtGNF8DehrnHtv21XXEMYRUocHqguyjknFHYfgY';
assert.equal(readAccountKey(upub).addresses('nested', 1)[0].address, '2Mww8dCYPUpKHofjgcXcBCEGmniw9CoaiD2');
const isPrivate = (input: string) => {
  try {
    readAccountKey(input);
  } catch (e) {
    return e instanceof KeyError && e.isPrivate;
  }
  return false;
};
assert.ok(isPrivate('zprvAdG4iTXWBoARxkkzNpNh8r6Qag3irQB8PzEMkAFeTRXxHpbF9z4QgEvBRmfvqWvGp42t42nvgGpNgYSJA9iefm1yYNZKEm7z6qUWCroSQnE'));
assert.ok(isPrivate(`${'abandon '.repeat(11)}about`));
assert.throws(() => readAccountKey(zpub.slice(0, 100)), KeyError);

// The networks and token contracts are those of the server.
const catalog = readFileSync(new URL('../../crates/turmite/src/chains/catalog.rs', import.meta.url), 'utf8');
for (const c of coins) {
  assert.ok(catalog.includes(`"${c.id}"`), `${c.id} is not in catalog.rs`);
  if (c.contract) assert.ok(catalog.includes(c.contract), `the contract of ${c.id} is not in catalog.rs`);
}

const coin = (id: string) => coins.find((c) => c.id === id)!;
const good: [string, string][] = [
  ['btc', 'bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu'],
  ['btc', 'bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr'],
  ['btc', '1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2'],
  ['usdc', '0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48'],
  ['usdttrc20', 'TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t'],
  ['sol', 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v'],
  ['ton', 'EQCxE6mUtQJKFnGfaROTKOt1lZbDiiX1kCixRv7Nw2Id_sDs'],
];
for (const [id, address] of good) {
  assert.ok(isAddress(coin(id), address), `${id} ${address}`);
  const at = address.length - 9;
  const wrong = address.slice(0, at) + (address[at] === '2' ? '3' : '2') + address.slice(at + 1);
  if (id !== 'sol' && id !== 'usdc') assert.ok(!isAddress(coin(id), wrong), `${id} accepts the wrong address ${wrong}`);
}
assert.ok(!isAddress(coin('usdc'), '0xa0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48'), 'a wrong EVM checksum passes');
assert.ok(!isAddress(coin('btc'), 'TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t'));

assert.equal(toUnits('25.5', 6), 25_500_000n);
assert.equal(toUnits('0.0000001', 6), undefined);
assert.equal(toUnits('1e3', 6), undefined);
const evm = '0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045';
assert.equal(paymentLink(coin('btc'), good[0][1], '0.001'), `bitcoin:${good[0][1]}?amount=0.001`);
assert.equal(paymentLink(coin('usdcbase'), evm, '25'), `ethereum:0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913@8453/transfer?address=${evm}&uint256=25000000`);
assert.equal(paymentLink(coin('eth'), evm, ''), `ethereum:${evm}@1`);

assert.match(qrSvg(good[0][1]), /^<svg .*<path d="M4 4h1v1h-1z/);

const body = '{"b":1.10,"a":{"d":"x/y","c":2}}';
const node = (hash: string, text: string) => createHmac(hash, 'secret').update(text).digest('hex');
assert.equal(await sortedSignature(body, 'secret'), node('sha512', '{"a":{"c":2,"d":"x/y"},"b":1.10}'));
assert.equal(await timestampSignature(body, 'secret', '1700000000'), `v1=${node('sha256', `1700000000.${body}`)}`);
console.log(`Tools check passed: ${coins.length} coins, keys, links and signatures.`);
