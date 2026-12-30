// The two signatures of a Turmite webhook, computed in the browser.
import { canonicalJson } from '@turmite/sdk';

const encoder = new TextEncoder();

async function hmac(hash: 'SHA-256' | 'SHA-512', secret: string, text: string): Promise<string> {
  const key = await crypto.subtle.importKey('raw', encoder.encode(secret), { name: 'HMAC', hash }, false, ['sign']);
  const mac = new Uint8Array(await crypto.subtle.sign('HMAC', key, encoder.encode(text)));
  return [...mac].map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** HMAC-SHA512 over the key-sorted JSON. Throws when the body is not JSON. */
export const sortedSignature = (body: string, secret: string) => hmac('SHA-512', secret, canonicalJson(body));

/** HMAC-SHA256 over the timestamp, a full stop and the raw body. */
export const timestampSignature = async (body: string, secret: string, timestamp: string) => `v1=${await hmac('SHA-256', secret, `${timestamp}.${body}`)}`;
