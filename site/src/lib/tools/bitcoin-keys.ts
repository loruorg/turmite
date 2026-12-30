// Reads a Bitcoin account public key, changes its prefix and lists its receive addresses. Runs in the browser.
import { ripemd160 } from '@noble/hashes/legacy.js';
import { sha256 } from '@noble/hashes/sha2.js';
import { bech32, createBase58check } from '@scure/base';
import { HDKey } from '@scure/bip32';

const base58check = createBase58check(sha256);
const hash160 = (data: Uint8Array) => ripemd160(sha256(data));

export type AddressType = 'segwit' | 'nested' | 'legacy';
type Network = 'main' | 'test';

interface Prefix {
  prefix: string;
  version: number;
  network: Network;
  /** Undefined: the prefix does not name an address type (xpub, tpub). */
  type?: AddressType;
}

const PUBLIC: Prefix[] = [
  { prefix: 'xpub', version: 0x0488b21e, network: 'main' },
  { prefix: 'ypub', version: 0x049d7cb2, network: 'main', type: 'nested' },
  { prefix: 'zpub', version: 0x04b24746, network: 'main', type: 'segwit' },
  { prefix: 'tpub', version: 0x043587cf, network: 'test' },
  { prefix: 'upub', version: 0x044a5262, network: 'test', type: 'nested' },
  { prefix: 'vpub', version: 0x045f1cf6, network: 'test', type: 'segwit' },
];
const XPUB = PUBLIC[0].version;
const PRIVATE = new Set([0x0488ade4, 0x049d7878, 0x04b2430c, 0x0295b005, 0x02aa7a99, 0x04358394, 0x044a4e28, 0x045f18bc, 0x024285b5, 0x02575048]);
const MULTISIG = new Set([0x0295b43f, 0x02aa7ed3, 0x024289ef, 0x02575483]);

export class KeyError extends Error {
  /** The input can spend coins, so the page must clear it. */
  readonly isPrivate: boolean;

  constructor(message: string, isPrivate = false) {
    super(message);
    this.isPrivate = isPrivate;
  }
}

export interface AccountKey {
  prefix: string;
  network: Network;
  /** The address type that the prefix names. */
  type?: AddressType;
  /** The same key with each prefix of its network. */
  forms: { prefix: string; key: string }[];
  addresses(type: AddressType, count: number): { path: string; address: string }[];
}

function withVersion(raw: Uint8Array, version: number): string {
  const out = Uint8Array.from(raw);
  new DataView(out.buffer).setUint32(0, version);
  return base58check.encode(out);
}

function addressOf(publicKey: Uint8Array, type: AddressType, network: Network): string {
  const hash = hash160(publicKey);
  const main = network === 'main';
  if (type === 'segwit') return bech32.encode(main ? 'bc' : 'tb', [0, ...bech32.toWords(hash)]);
  if (type === 'nested') return base58check.encode(Uint8Array.from([main ? 0x05 : 0xc4, ...hash160(Uint8Array.from([0, 20, ...hash]))]));
  return base58check.encode(Uint8Array.from([main ? 0x00 : 0x6f, ...hash]));
}

export function readAccountKey(input: string): AccountKey {
  const text = input.trim();
  if (/^([a-z]+\s+){11,}[a-z]+$/i.test(text)) throw new KeyError('This looks like a seed phrase. Never enter it on a website. Use the account public key.', true);
  let raw: Uint8Array;
  try {
    raw = base58check.decode(text);
  } catch {
    throw new KeyError('This is not a valid extended public key. Check that you copied all of it.');
  }
  if (raw.length !== 78) throw new KeyError('This is not an extended public key. It starts with xpub, ypub or zpub.');
  const version = new DataView(raw.buffer, raw.byteOffset).getUint32(0);
  if (PRIVATE.has(version) || raw[45] === 0) throw new KeyError('This is a private key. It can spend your coins, so never enter it on a website. Use the public key of the account.', true);
  if (MULTISIG.has(version)) throw new KeyError('This is one key of a multisig wallet. Its addresses need the keys of all signers.');
  const found = PUBLIC.find((p) => p.version === version);
  if (!found) throw new KeyError('This is not a Bitcoin account key. The key of another coin has its own prefix.');
  const receive = HDKey.fromExtendedKey(withVersion(raw, XPUB)).deriveChild(0);
  return {
    prefix: found.prefix,
    network: found.network,
    type: found.type,
    forms: PUBLIC.filter((p) => p.network === found.network).map((p) => ({ prefix: p.prefix, key: withVersion(raw, p.version) })),
    addresses: (type, count) =>
      Array.from({ length: count }, (_, i) => ({
        path: `0/${i}`,
        address: addressOf(receive.deriveChild(i).publicKey as Uint8Array, type, found.network),
      })),
  };
}
