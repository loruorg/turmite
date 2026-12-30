import fs from 'node:fs';
import type { APIRoute } from 'astro';
import { parse } from 'yaml';
import { OPENAPI_FILE } from '../lib/openapi';

export const GET: APIRoute = () =>
  new Response(JSON.stringify(parse(fs.readFileSync(OPENAPI_FILE, 'utf8'))), {
    headers: { 'Content-Type': 'application/json; charset=utf-8' },
  });
