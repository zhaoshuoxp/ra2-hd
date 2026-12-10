// Phase-3 W2: rasterize the Electron app's per-mission HD loading pages
// (interface-hd.json "loading.variants", SVG) to PNG with Chrome, the
// renderer the Electron app draws them with.
// Usage: node render_loading_pages.mjs <campaign root> <output root>
//   campaign root: <resources>/campaign (RA2HD_RESOURCES)
//   output: <output root>/<edition>/<mission>/loading-<density>x.png
// RA2HD_ELECTRON: the Electron RA2 HD checkout (`eval "$(python3 ra2hd/tools/ra2hd_paths.py --shell)"`).
const ELECTRON = process.env.RA2HD_ELECTRON;
if (!ELECTRON) throw new Error('RA2HD_ELECTRON is not set (ra2hd/tools/ra2hd_paths.py --shell)');
const { chromium } = await import(`${ELECTRON}/node_modules/playwright/index.mjs`);
import { readFileSync, readdirSync, existsSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';

const [root, outRoot] = process.argv.slice(2);
const browser = await chromium.launch({
  executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  headless: true,
});
let count = 0;
for (const edition of ['ra2', 'yr']) {
  for (const mission of readdirSync(join(root, edition)).sort()) {
    const meta = join(root, edition, mission, 'interface-hd.json');
    if (!existsSync(meta)) continue;
    const loading = JSON.parse(readFileSync(meta, 'utf8')).loading;
    if (!loading) continue;
    const [lw, lh] = loading.logical;
    for (const variant of loading.variants ?? [{ file: loading.file, density: 2 }]) {
      const w = lw * variant.density;
      const h = lh * variant.density;
      const svg = readFileSync(join(root, edition, mission, variant.file), 'utf8')
        .replace(/<svg([^>]*?) width="[^"]*" height="[^"]*"/, `<svg$1 width="${w}" height="${h}"`);
      const page = await browser.newPage({ viewport: { width: w, height: h } });
      await page.setContent(`<html><body style="margin:0;background:transparent">${svg}</body></html>`);
      const dir = join(outRoot, edition, mission);
      mkdirSync(dir, { recursive: true });
      await page.screenshot({
        path: join(dir, `loading-${variant.density}x.png`),
        omitBackground: true,
        clip: { x: 0, y: 0, width: w, height: h },
      });
      await page.close();
      count += 1;
    }
  }
}
await browser.close();
console.log(`rendered ${count} pages`);
