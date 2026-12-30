// Payment links and address checks for the coins that Turmite takes. The link formats are those of the Turmite checkout.
import { sha256 } from '@noble/hashes/sha2.js';
import { keccak_256 } from '@noble/hashes/sha3.js';
import { base58, base64url, bech32, bech32m, createBase58check } from '@scure/base';

const base58check = createBase58check(sha256);

type Family = 'bitcoin' | 'monero' | 'evm' | 'tron' | 'solana' | 'ton';

export interface Coin {
  id: string;
  symbol: string;
  network: string;
  family: Family;
  decimals: number;
  chainId?: number;
  contract?: string;
}

const evm = (id: string, symbol: string, network: string, chainId: number, decimals: number, contract?: string): Coin => ({ id, symbol, network, family: 'evm', decimals, chainId, contract });

export const coins: Coin[] = [
  { id: 'btc', symbol: 'BTC', network: 'Bitcoin', family: 'bitcoin', decimals: 8 },
  { id: 'xmr', symbol: 'XMR', network: 'Monero', family: 'monero', decimals: 12 },
  { id: 'usdttrc20', symbol: 'USDT', network: 'Tron', family: 'tron', decimals: 6, contract: 'TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t' },
  evm('usdterc20', 'USDT', 'Ethereum', 1, 6, '0xdAC17F958D2ee523a2206206994597C13D831ec7'),
  evm('usdtbsc', 'USDT', 'BNB Smart Chain', 56, 18, '0x55d398326f99059fF775485246999027B3197955'),
  evm('usdtmatic', 'USDT', 'Polygon', 137, 6, '0xc2132D05D31c914a87C6611C10748AEb04B58e8F'),
  { id: 'usdtsol', symbol: 'USDT', network: 'Solana', family: 'solana', decimals: 6, contract: 'Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB' },
  evm('usdc', 'USDC', 'Ethereum', 1, 6, '0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48'),
  evm('usdcbase', 'USDC', 'Base', 8453, 6, '0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913'),
  evm('usdcmatic', 'USDC', 'Polygon', 137, 6, '0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359'),
  evm('usdcbsc', 'USDC', 'BNB Smart Chain', 56, 18, '0x8AC76a51cc950d9822D68b83fE1Ad97B32Cd580d'),
  { id: 'usdcsol', symbol: 'USDC', network: 'Solana', family: 'solana', decimals: 6, contract: 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v' },
  evm('eth', 'ETH', 'Ethereum', 1, 18),
  evm('ethbase', 'ETH', 'Base', 8453, 18),
  evm('pol', 'POL', 'Polygon', 137, 18),
  evm('bnbbsc', 'BNB', 'BNB Smart Chain', 56, 18),
  { id: 'trx', symbol: 'TRX', network: 'Tron', family: 'tron', decimals: 6 },
  { id: 'sol', symbol: 'SOL', network: 'Solana', family: 'solana', decimals: 9 },
  { id: 'ton', symbol: 'TON', network: 'TON', family: 'ton', decimals: 9 },
];

export const coinLabel = (c: Coin) => `${c.symbol} on ${c.network}`;

/** Wallets disagree on the links of these networks, so the QR code of the Turmite checkout holds the address only. */
export const addressOnly = (c: Coin) => c.family === 'evm' || c.family === 'tron';

const attempt = <T>(read: () => T): T | undefined => {
  try {
    return read();
  } catch {
    return undefined;
  }
};

function isEvm(address: string): boolean {
  if (!/^0x[0-9a-fA-F]{40}$/.test(address)) return false;
  const hex = address.slice(2);
  if (hex === hex.toLowerCase() || hex === hex.toUpperCase()) return true;
  const hash = keccak_256(new TextEncoder().encode(hex.toLowerCase()));
  return [...hex].every((c, i) => !/[a-fA-F]/.test(c) || (((hash[i >> 1] >> (i % 2 ? 0 : 4)) & 15) >= 8) === (c === c.toUpperCase()));
}

function isBitcoin(address: string): boolean {
  if (/^bc1/i.test(address)) {
    const word = (codec: typeof bech32 | typeof bech32m) => attempt(() => codec.decode(address as `${string}1${string}`))?.words[0];
    return word(bech32) === 0 || (word(bech32m) ?? 0) > 0;
  }
  const raw = attempt(() => base58check.decode(address));
  return raw?.length === 21 && (raw[0] === 0 || raw[0] === 5);
}

function isTon(address: string): boolean {
  const raw = attempt(() => base64url.decode(address.replaceAll('+', '-').replaceAll('/', '_')));
  if (raw?.length !== 36) return false;
  let crc = 0;
  for (const byte of raw.subarray(0, 34)) {
    crc ^= byte << 8;
    for (let i = 0; i < 8; i++) crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff;
  }
  return crc === ((raw[34] << 8) | raw[35]) && !(raw[0] & 0x80);
}

/** Checks the format and, where the address has one, the checksum of a mainnet address. */
export function isAddress(coin: Coin, address: string): boolean {
  switch (coin.family) {
    case 'bitcoin':
      return isBitcoin(address);
    case 'monero':
      return /^[48][1-9A-HJ-NP-Za-km-z]{94}$/.test(address) || /^4[1-9A-HJ-NP-Za-km-z]{105}$/.test(address);
    case 'evm':
      return isEvm(address);
    case 'tron': {
      const raw = attempt(() => base58check.decode(address));
      return raw?.length === 21 && raw[0] === 0x41;
    }
    case 'solana':
      return attempt(() => base58.decode(address))?.length === 32;
    case 'ton':
      return isTon(address);
  }
}

/** "25.5" in the smallest unit of a coin with 6 decimals is 25500000. Undefined: not an amount of this coin. */
export function toUnits(amount: string, decimals: number): bigint | undefined {
  const m = amount.trim().match(/^(\d+)(?:\.(\d+))?$/);
  if (!m || (m[2] ?? '').length > decimals) return undefined;
  return BigInt(m[1] + (m[2] ?? '').padEnd(decimals, '0'));
}

export function paymentLink(coin: Coin, address: string, amount: string): string {
  const units = toUnits(amount, coin.decimals) ?? 0n;
  const value = amount.trim();
  switch (coin.family) {
    case 'bitcoin':
      return `bitcoin:${address}${units ? `?amount=${value}` : ''}`;
    case 'monero':
      return `monero:${address}${units ? `?tx_amount=${value}` : ''}`;
    case 'evm':
      return coin.contract
        ? `ethereum:${coin.contract}@${coin.chainId}/transfer?address=${address}${units ? `&uint256=${units}` : ''}`
        : `ethereum:${address}@${coin.chainId}${units ? `?value=${units}` : ''}`;
    case 'solana': {
      const query = [units ? `amount=${value}` : '', coin.contract ? `spl-token=${coin.contract}` : ''].filter(Boolean).join('&');
      return `solana:${address}${query ? `?${query}` : ''}`;
    }
    case 'ton':
      return `ton://transfer/${address}${units ? `?amount=${units}` : ''}`;
    case 'tron': {
      const query = [units ? `amount=${value}` : '', coin.contract ? `token=${coin.contract}` : ''].filter(Boolean).join('&');
      return `tron:${address}${query ? `?${query}` : ''}`;
    }
  }
}
