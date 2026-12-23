// Draws public/favicon.ico: the logo of the header (templates/partials/
// logo.html), white on a square of --accent of public/assets/css/
// tokens.css with round corners, at 16, 32, 48 and 256 px. Run it again
// after a change of --accent:
//
//   node scripts/favicon.mjs        (from crates/ink-worker; needs Chromium
//                                    for Playwright, as the browser tests)
//
// The file is an ICO with PNG images (Windows Vista and later, every
// current browser).
import { readFileSync, writeFileSync } from 'node:fs';
import { chromium } from 'playwright';

const here = new URL('..', import.meta.url);
const tokens = readFileSync(new URL('public/assets/css/tokens.css', here), 'utf8');
const accent = tokens.match(/--accent:\s*(#[0-9a-f]{6});/i)?.[1];
if (!accent) throw new Error('no --accent in tokens.css');
const logo = readFileSync(new URL('templates/partials/logo.html', here), 'utf8').match(/<svg[\s\S]*<\/svg>/)[0];

const SIZES = [16, 32, 48, 256];
const browser = await chromium.launch();
const page = await browser.newPage();
const images = [];
for (const size of SIZES) {
  await page.setViewportSize({ width: size, height: size });
  // The icon fills 60% of the square, as in the header (14 of 28 px, with
  // a heavier line at small sizes so that it stays visible).
  const icon = Math.round(size * 0.6);
  const svg = logo.replace(/width="14" height="14"/, `width="${icon}" height="${icon}"`)
    .replace('stroke-width="2"', `stroke-width="${size <= 16 ? 2.6 : 2.2}"`);
  await page.setContent(`<body style="margin:0;background:transparent">
    <div style="width:${size}px;height:${size}px;border-radius:${size * 0.22}px;background:${accent};color:#fff;display:flex;align-items:center;justify-content:center">${svg}</div>`);
  images.push(await page.screenshot({ omitBackground: true, type: 'png' }));
}
await browser.close();

// ICONDIR (6 bytes), one ICONDIRENTRY (16 bytes) for each image, then the
// PNG files.
const header = Buffer.alloc(6 + 16 * images.length);
header.writeUInt16LE(0, 0);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(images.length, 4);
let offset = header.length;
images.forEach((png, i) => {
  const at = 6 + 16 * i;
  const size = SIZES[i] === 256 ? 0 : SIZES[i]; // 0 means 256
  header.writeUInt8(size, at);
  header.writeUInt8(size, at + 1);
  header.writeUInt16LE(1, at + 4); // colour planes
  header.writeUInt16LE(32, at + 6); // bits per pixel
  header.writeUInt32LE(png.length, at + 8);
  header.writeUInt32LE(offset, at + 12);
  offset += png.length;
});
writeFileSync(new URL('public/favicon.ico', here), Buffer.concat([header, ...images]));
console.log(`public/favicon.ico: ${SIZES.join(', ')} px in ${accent}`);
