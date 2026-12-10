// Phase-3 W2: the RA2 campaign page's faction emblems at 2x, as the
// Electron app draws them: the idle emblem is the HD selection foreground's
// crop at its anchor; each active frame adds the vector arrows
// (CampaignChrome.tsx CampaignArrows, travel (frame-1)*10).
// Usage: node render_campaign_emblems.mjs <selection-2x.png> <frames.json> <output dir>
//   frames.json: {allied|tutorial|soviet: [hash of frame 0, ..., frame 7]}
// RA2HD_ELECTRON: the Electron RA2 HD checkout (`eval "$(python3 ra2hd/tools/ra2hd_paths.py --shell)"`).
const ELECTRON = process.env.RA2HD_ELECTRON;
if (!ELECTRON) throw new Error('RA2HD_ELECTRON is not set (ra2hd/tools/ra2hd_paths.py --shell)');
const { chromium } = await import(`${ELECTRON}/node_modules/playwright/index.mjs`);
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const [selection, framesPath, out] = process.argv.slice(2);
const frames = JSON.parse(readFileSync(framesPath, 'utf8'));
const image = 'data:image/png;base64,' + readFileSync(selection).toString('base64');
const specs = {
  allied: { anchor: [30, 26], size: [570, 135], x: 4, right: 491, y: 15, color: '#299bfa', light: '#74edff', dark: '#0956b7' },
  tutorial: { anchor: [82, 187], size: [468, 108], x: 4, right: 389, y: 19, color: '#ffe32a', light: '#ffffac', dark: '#c49700' },
  soviet: { anchor: [98, 298], size: [444, 149], x: 5, right: 363, y: 70, color: '#ff262a', light: '#ff918f', dark: '#b60912' },
};
const arrows = (l, frame) => {
  if (!frame) return '';
  const travel = (frame - 1) * 10;
  return `<defs><linearGradient id="body" x2="0" y2="1"><stop stop-color="${l.light}"/>
    <stop offset=".43" stop-color="${l.color}"/><stop offset="1" stop-color="${l.dark}"/></linearGradient></defs>` +
    [false, true].map(mirror => `<g transform="${mirror ? `translate(${l.right - travel + 75} ${l.y}) scale(-1 1)`
      : `translate(${l.x + travel} ${l.y})`}">
      <path d="M1 7H22L31 0L75 20L31 40L22 33H1Z" fill="url(#body)" stroke="${l.dark}" stroke-width=".6"/>
      <path d="M1 7H22L31 0V13L22 15H4Z" fill="${l.light}"/>
      <path d="M31 0L75 20L31 13Z" fill="${l.light}"/>
      <path d="M31 13L75 20L31 40Z" fill="${l.color}"/>
      <path d="M4 15H22V33H1Z" fill="${l.color}"/>
      <path d="M22 15L31 13V40L22 33Z" fill="${l.dark}" opacity=".38"/>
      <path d="M2 7H22L31 .6L74 20" fill="none" stroke="${l.light}" stroke-width=".7"/></g>`).join('');
};
const browser = await chromium.launch({
  executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', headless: true });
for (const [faction, hashes] of Object.entries(frames)) {
  const s = specs[faction];
  const [w, h] = s.size;
  for (const [frame, hash] of hashes.entries()) {
    const page = await browser.newPage({ viewport: { width: w * 2, height: h * 2 } });
    await page.setContent(`<html><body style="margin:0"><svg xmlns="http://www.w3.org/2000/svg" width="${w * 2}" height="${h * 2}"
      viewBox="0 0 ${w} ${h}"><image href="${image}" x="${-s.anchor[0]}" y="${-s.anchor[1]}" width="632" height="568"/>
      ${arrows(s, frame)}</svg></body></html>`);
    await page.waitForTimeout(50);
    await page.screenshot({ path: join(out, `${hash}.png`), clip: { x: 0, y: 0, width: w * 2, height: h * 2 } });
    await page.close();
  }
}
await browser.close();
