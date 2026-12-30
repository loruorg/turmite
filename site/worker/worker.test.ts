import assert from 'node:assert/strict';
import { test } from 'node:test';
import { closest } from './closest.ts';
import { wantsMarkdown } from './index.ts';

const page = (path: string, title: string, description = '') => ({ path, title, description });
const pages = [
  page('/', 'Turmite', 'Self-hosted crypto payment gateway'),
  page('/pricing/', 'Pricing', 'Turmite is free'),
  page('/docs/quick-start/', 'Quick start', 'Run Turmite on your computer in demo mode'),
  page('/docs/install/', 'Install on a server', 'Install Turmite on a Linux server'),
  page('/docs/webhooks/', 'Webhooks', 'Learn about each status change'),
  page('/docs/verify-webhooks/', 'Verify webhooks', 'Check the signature'),
  page('/docs/node-providers/', 'Choose nodes', 'Which node to use for each network'),
];
const first = (path: string) => closest(path, pages)[0]?.path;

test('finds the page for a small mistake or another word order', () => {
  assert.equal(first('/docs/webhook'), '/docs/webhooks/');
  assert.equal(first('/docs/en/latest/webhook-verify.html'), '/docs/verify-webhooks/');
  assert.equal(first('/docs/quickstart'), '/docs/quick-start/');
  assert.equal(first('/docs/installation.md'), '/docs/install/');
  assert.equal(first('/price'), '/pricing/');
});

test('finds nothing for a path without a match, and at most ten pages', () => {
  assert.deepEqual(closest('/wp-login.php', pages), []);
  assert.deepEqual(closest('/', pages), []);
  assert.equal(closest('/webhooks', Array.from({ length: 30 }, (_, i) => page(`/webhooks-${i}/`, 'Webhooks'))).length, 10);
});

test('sends Markdown only to a client that names it first', () => {
  assert.equal(wantsMarkdown('text/markdown, text/html;q=0.9, */*;q=0.1'), true);
  assert.equal(wantsMarkdown('text/markdown, */*'), true);
  assert.equal(wantsMarkdown('text/html,application/xhtml+xml,*/*;q=0.8'), false);
  assert.equal(wantsMarkdown('text/html, text/markdown;q=0.5'), false);
  assert.equal(wantsMarkdown('*/*'), false);
  assert.equal(wantsMarkdown(null), false);
});
