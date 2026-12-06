// Fetches the unlisted Firefox add-on addons.mozilla.org signed for a version, as the release
// asset `vexdom-<version>-firefox.xpi` (browsers.rs `signed_addon_url`) beside the `updates.json`
// Firefox polls (the `update_url` in wxt.config.ts). release.yml and firefox-addon.yml run it:
//
//   bun scripts/amo.ts <version> <out-dir> [--wait <minutes>]
//
// Exit 0: both files written. Exit 2: AMO has no such version (`web-ext sign` submits it).
// Exit 3: AMO holds the version but has not signed it within the wait (a human review).
// Reads AMO_JWT_ISSUER and AMO_JWT_SECRET; node builtins only, so it runs without `bun install`.
import { createHash, createHmac, randomUUID } from 'node:crypto';
import { mkdirSync, renameSync, writeFileSync } from 'node:fs';

const ADDON = 'vexdom@nguyenthdat.github.io';
const RELEASES = 'https://github.com/bitbytelabio/vexdom/releases/download';
const API = 'https://addons.mozilla.org/api/v5/addons/addon';
const POLL_MS = 30_000;

const [version, outDir, flag, minutes] = process.argv.slice(2);
if (!version || !outDir || (flag !== undefined && (flag !== '--wait' || !(Number(minutes) >= 0)))) {
  console.error('usage: bun scripts/amo.ts <version> <out-dir> [--wait <minutes>]');
  process.exit(64);
}
const issuer = process.env.AMO_JWT_ISSUER;
const secret = process.env.AMO_JWT_SECRET;
if (!issuer || !secret) {
  console.error('AMO_JWT_ISSUER and AMO_JWT_SECRET must be set');
  process.exit(64);
}

// AMO's API auth: an HS256 JWT signed with the API secret, good for one request.
function authorization(): string {
  const encode = (value: object) => Buffer.from(JSON.stringify(value)).toString('base64url');
  const iat = Math.floor(Date.now() / 1000);
  const unsigned = `${encode({ alg: 'HS256', typ: 'JWT' })}.${encode({ iss: issuer, jti: randomUUID(), iat, exp: iat + 60 })}`;
  return `JWT ${unsigned}.${createHmac('sha256', secret!).update(unsigned).digest('base64url')}`;
}

function amo(url: string): Promise<Response> {
  return fetch(url, { headers: { Authorization: authorization(), Accept: 'application/json' } });
}

interface Version {
  file: { status: string; url: string; hash: string } | null;
  edit_url: string;
}

const deadline = Date.now() + Number(minutes ?? 0) * 60_000;
let signed: Version['file'];
for (;;) {
  const response = await amo(`${API}/${encodeURIComponent(ADDON)}/versions/v${encodeURIComponent(version)}/`);
  if (response.status === 404) {
    console.log(`AMO has no version ${version}`);
    process.exit(2);
  }
  if (!response.ok) throw new Error(`AMO answered ${response.status}: ${await response.text()}`);
  const { file, edit_url } = (await response.json()) as Version;
  if (file?.status === 'public') {
    signed = file;
    break;
  }
  if (file?.status === 'disabled') throw new Error(`AMO rejected version ${version}: ${edit_url}`);
  if (Date.now() + POLL_MS > deadline) {
    console.log(`AMO has not signed version ${version} yet (${file?.status ?? 'no file'}): ${edit_url}`);
    process.exit(3);
  }
  await new Promise((resolve) => setTimeout(resolve, POLL_MS));
}

const download = await amo(signed.url);
if (!download.ok) throw new Error(`downloading ${signed.url} failed: ${download.status}`);
const xpi = Buffer.from(await download.arrayBuffer());
const digest = `sha256:${createHash('sha256').update(xpi).digest('hex')}`;
if (digest !== signed.hash) throw new Error(`${signed.url} is ${digest}, AMO lists ${signed.hash}`);

const name = `vexdom-${version}-firefox.xpi`;
mkdirSync(outDir, { recursive: true });
writeFileSync(`${outDir}/${name}.part`, xpi);
renameSync(`${outDir}/${name}.part`, `${outDir}/${name}`);
const updates = { addons: { [ADDON]: { updates: [{ version, update_link: `${RELEASES}/v${version}/${name}` }] } } };
writeFileSync(`${outDir}/updates.json`, `${JSON.stringify(updates)}\n`);
console.log(`wrote ${outDir}/${name} and updates.json`);
