// The xpub tool: lists the receive addresses of a key while the user types.
import { KeyError, readAccountKey, type AddressType } from '../../lib/tools/bitcoin-keys';

const EXAMPLE = 'zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs';
const COUNT = 10;

const form = document.querySelector<HTMLFormElement>('[data-xpub]')!;
const input = form.querySelector('textarea')!;
const error = form.querySelector<HTMLElement>('[data-error]')!;
const result = document.querySelector<HTMLElement>('[data-result]')!;
let last = '';

function row(name: string, value: string): HTMLTableRowElement {
  const tr = document.createElement('tr');
  const th = document.createElement('th');
  const td = document.createElement('td');
  th.scope = 'row';
  th.textContent = name;
  td.textContent = value;
  tr.append(th, td);
  return tr;
}

function update() {
  const text = input.value.trim();
  error.hidden = true;
  result.hidden = true;
  if (!text) return;
  try {
    const key = readAccountKey(text);
    const types = form.elements.namedItem('type') as RadioNodeList;
    // A new key with ypub or zpub names its address type. The user can still select another one.
    if (key.type && text !== last) types.value = key.type;
    last = text;
    result.querySelector('[data-addresses]')!.replaceChildren(...key.addresses(types.value as AddressType, COUNT).map((a) => row(a.path, a.address)));
    result.querySelector('[data-forms]')!.replaceChildren(...key.forms.map((f) => row(f.prefix, f.key)));
    result.hidden = false;
  } catch (e) {
    if (!(e instanceof KeyError)) throw e;
    if (e.isPrivate) input.value = '';
    error.textContent = e.message;
    error.hidden = false;
  }
}

form.addEventListener('input', update);
form.addEventListener('submit', (e) => e.preventDefault());
form.querySelector('[data-example]')!.addEventListener('click', () => {
  input.value = EXAMPLE;
  update();
});
