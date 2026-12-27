// Questions on the home page. The page text and its FAQPage data both use this list.
export interface Question {
  q: string;
  /** HTML with links only. */
  a: string;
}

export const questions: Question[] = [
  {
    q: 'What does Turmite cost?',
    a: 'Nothing. The code has the MIT license, and there is no paid edition, no fee per payment and no account. You pay for your server and the network fees of each chain.',
  },
  {
    q: 'Do I need to run my own nodes?',
    a: 'For Bitcoin you need Bitcoin Core, and for Monero you need monero-wallet-rpc. For the other seven networks, the URL of an RPC provider is enough. You can add more than one node per network. <a href="/docs/nodes/">Networks and nodes</a>',
  },
  {
    q: 'Can customers pay with other coins?',
    a: 'Yes, if you add your own Trocador API key. The customer pays with a coin that Trocador lists, and the exchange sends a coin that you accept to the payment address. <a href="/docs/exchange/">Pay with another coin</a>',
  },
  {
    q: 'What happens when a customer sends too little or pays late?',
    a: 'Turmite accepts a payment that is less than 1% short. For a larger gap, the status is <code>partially_paid</code> and the customer can send the rest. It also watches for coins that arrive after the payment expired. <a href="/docs/statuses/">Payment statuses</a>',
  },
  {
    q: 'Can I try it without real coins?',
    a: 'Yes. Demo mode runs on your computer with simulated chains. A testnet install uses the public test networks. <a href="/docs/quick-start/">Quick start</a>',
  },
  {
    q: 'Which server do I need?',
    a: 'A Linux server, amd64 or arm64, with ports 80 and 443 open and a host name. The install script supports Ubuntu and Debian. The repository also has files for Docker Compose and Kubernetes. <a href="/docs/install/">Install on a server</a>',
  },
];
