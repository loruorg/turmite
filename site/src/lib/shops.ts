// The invented shops of the checkout demo, one for each ready-made theme.
export interface Shop {
  /** The theme in crates/turmite/assets/themes.json. */
  id: string;
  name: string;
  host: string;
  item: string;
  price: number;
  coin: string;
  network: string;
  /** The logo, 32 x 32. Empty: the first letter of the name. */
  logo: string;
}

export const shops: Shop[] = [
  { id: 'paper', name: 'Fieldnote Press', host: 'pay.fieldnote.example', item: 'Linen notebook, A5', price: 25, coin: 'USDC', network: 'Base', logo: '' },
  {
    id: 'night',
    name: 'Night Owl Hosting',
    host: 'pay.nightowl.example',
    item: 'Small server, 3 months',
    price: 36,
    coin: 'BTC',
    network: 'Bitcoin',
    logo: '<path fill="#8ab4ff" d="M0 0h32v32H0z"/><path fill="#0b0d12" d="M6 7l6 3h8l6-3v11a10 10 0 0 1-20 0z"/><circle cx="12" cy="16" r="3.4" fill="#8ab4ff"/><circle cx="20" cy="16" r="3.4" fill="#8ab4ff"/><path fill="#8ab4ff" d="M14.4 20h3.2L16 23z"/>',
  },
  {
    id: 'roast',
    name: 'Kiln & Bean',
    host: 'pay.kilnandbean.example',
    item: 'Sidamo beans, 1 kg',
    price: 32,
    coin: 'USDT',
    network: 'Tron',
    logo: '<path fill="#9a4a1c" d="M0 0h32v32H0z"/><g transform="rotate(35 16 16)"><ellipse cx="16" cy="16" rx="7" ry="10" fill="#fbf6ef"/><path d="M16 6c-4 4 4 8 0 20" fill="none" stroke="#9a4a1c" stroke-width="2.4"/></g>',
  },
  {
    id: 'arcade',
    name: 'Pixel Cellar',
    host: 'pay.pixelcellar.example',
    item: 'Game key, Moss Runner',
    price: 15,
    coin: 'SOL',
    network: 'Solana',
    logo: '<path fill="#39ff88" d="M0 0h32v32H0z"/><path fill="#07070d" d="M9 7h3v3H9zM20 7h3v3h-3zM9 10h14v3H9zM6 13h20v6H6zM9 19h3v3H9zM20 19h3v3h-3zM12 22h3v3h-3zM17 22h3v3h-3z"/><path fill="#39ff88" d="M11 14h3v3h-3zM18 14h3v3h-3z"/>',
  },
  {
    id: 'bloom',
    name: 'Petal Post',
    host: 'pay.petalpost.example',
    item: 'Peony bouquet',
    price: 48,
    coin: 'ETH',
    network: 'Ethereum',
    logo: '<path fill="#ffd3e1" d="M0 0h32v32H0z"/><g fill="#d6336c"><circle cx="16" cy="9.6" r="5"/><circle cx="22.1" cy="14" r="5"/><circle cx="19.8" cy="21.2" r="5"/><circle cx="12.2" cy="21.2" r="5"/><circle cx="9.9" cy="14" r="5"/></g><circle cx="16" cy="16" r="3.6" fill="#ffd3e1"/>',
  },
  {
    id: 'fjord',
    name: 'Nordvik Kayaks',
    host: 'pay.nordvik.example',
    item: 'Day trip for two',
    price: 140,
    coin: 'XMR',
    network: 'Monero',
    logo: '<path fill="#0b6e8f" d="M0 0h32v32H0z"/><path fill="#fff" d="M3 21 12 8l5 7 3-4 9 10z"/><path d="M3 25.5c3-2 5.5 2 8.7 0s5.5 2 8.7 0 5.3 2 8.6 0" fill="none" stroke="#fff" stroke-width="2"/>',
  },
  {
    id: 'grove',
    name: 'Fern & Soil',
    host: 'pay.fernandsoil.example',
    item: 'Monstera, 60 cm',
    price: 39,
    coin: 'TON',
    network: 'TON',
    logo: '<path fill="#3f7d20" d="M0 0h32v32H0z"/><path fill="#e6eddc" d="M25 7C12 7 7 13 7 25c12 0 18-5 18-18z"/><path d="M7 25 19 13" stroke="#3f7d20" stroke-width="2.2" fill="none"/>',
  },
  {
    id: 'signal',
    name: 'Loudhaus',
    host: 'pay.loudhaus.example',
    item: 'Friday night ticket',
    price: 60,
    coin: 'USDC',
    network: 'Polygon',
    logo: '<path fill="#0a0a0a" d="M0 0h32v32H0z"/><path fill="#ffd60a" d="M6 13h3v6H6zM11 9h3v14h-3zM16 5h3v22h-3zM21 10h3v12h-3zM26 14h3v4h-3z"/>',
  },
];
