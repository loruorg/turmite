// The demo and the server must make the same colours from a palette. The server's tests write the file.
import { readFileSync } from 'node:fs';
import { tokens, type Palette } from '../src/lib/theme.ts';

const file = new URL('../../crates/turmite/tests/fixtures/palettes.json', import.meta.url);
const rows: { palette: Palette; tokens: Record<string, string> }[] = JSON.parse(readFileSync(file, 'utf8'));
let failed = 0;
for (const { palette, tokens: want } of rows) {
  const got = tokens(palette);
  for (const name of new Set([...Object.keys(want), ...Object.keys(got)])) {
    if (got[name] === want[name]) continue;
    failed++;
    console.error(`${JSON.stringify(palette)}: ${name} is ${got[name]} here and ${want[name]} on the server`);
  }
}
if (failed) process.exit(1);
console.log(`Theme colours: ${rows.length} palettes match the server.`);
