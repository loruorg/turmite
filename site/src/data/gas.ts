// The gas of one flush of the deposit factory, measured on mainnet forks. contracts/test/fork/GasTable.t.sol makes the numbers.
export const batches = [1, 5, 20, 50] as const;

export interface GasRow {
  network: string;
  coin: string;
  /** Gas of the whole transaction, after refunds, for each number in `batches`. */
  gas: [number, number, number, number];
}

export const gasRows: GasRow[] = [
  { network: 'Ethereum', coin: 'USDT', gas: [100178, 338581, 1232662, 3021270] },
  { network: 'Ethereum', coin: 'USDC', gas: [99537, 333376, 1210342, 2964720] },
  { network: 'Ethereum', coin: 'ETH', gas: [85434, 317021, 1185542, 2923030] },
  { network: 'Base', coin: 'USDC', gas: [99359, 332486, 1206782, 2955820] },
  { network: 'Polygon', coin: 'USDT', gas: [96735, 335366, 1230302, 3020620] },
  { network: 'Polygon', coin: 'USDC', gas: [99359, 332486, 1206782, 2955820] },
  { network: 'BNB Smart Chain', coin: 'USDT', gas: [88048, 309931, 1142062, 2806770] },
  { network: 'BNB Smart Chain', coin: 'USDC', gas: [96081, 324096, 1179222, 2889920] },
];

export const gasPage = {
  path: '/research/evm-deposit-gas/',
  title: 'What it costs to collect a USDT or USDC deposit',
  h1: 'What it costs to collect a crypto deposit',
};
