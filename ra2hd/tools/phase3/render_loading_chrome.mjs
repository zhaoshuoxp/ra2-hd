// Phase-3 W2: the campaign loading screen's HD title strip and progress bar,
// as the Electron app draws them (CampaignChrome.tsx, CampaignLoadingProgress.tsx),
// rendered with Chrome at a density: title.png (800x40), bar-empty.png and
// bar-full.png (800x40; the full bar has every segment lit).
// Usage: node render_loading_chrome.mjs <output dir> <density>
// RA2HD_ELECTRON: the Electron RA2 HD checkout (`eval "$(python3 ra2hd/tools/ra2hd_paths.py --shell)"`).
const ELECTRON = process.env.RA2HD_ELECTRON;
if (!ELECTRON) throw new Error('RA2HD_ELECTRON is not set (ra2hd/tools/ra2hd_paths.py --shell)');
const { chromium } = await import(`${ELECTRON}/node_modules/playwright/index.mjs`);
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const [out, densityArg] = process.argv.slice(2);
const d = Number(densityArg);
const housing = 'data:image/png;base64,' + readFileSync(
  `${ELECTRON}/public/res/presentation/campaign-loading-housing-r2.png`).toString('base64');
const width = 800, left = 172, length = width - 344;
const steel = `<linearGradient id="steel" x2="0" y2="1"><stop stop-color="#282a2d"/><stop offset=".1" stop-color="#f6f7f8"/>
  <stop offset=".23" stop-color="#aeb3bb"/><stop offset=".52" stop-color="#5f6570"/>
  <stop offset=".8" stop-color="#969da8"/><stop offset="1" stop-color="#202126"/></linearGradient>`;
const title = `${steel}<rect x="1" y="1" width="${width - 2}" height="38" rx="5" fill="url(#steel)" stroke="#1b1d20"/>
  <rect x="6" y="6" width="${width - 12}" height="29" rx="1" fill="#030404" stroke="#44474c"/>
  <path d="M7 4H${width - 7}" stroke="#f2f4fa" stroke-width=".7"/>`;
const slices = [{ x: 0, w: 172, start: 0, sw: 381.41 }, { x: 172, w: width - 344, start: 381.41, sw: 1011.18 },
  { x: width - 172, w: 172, start: 1392.59, sw: 381.41 }].map(s =>
  `<svg x="${s.x}" y="-12.35" width="${s.w}" height="52.35" viewBox="${s.start} 385 ${s.sw} 106" preserveAspectRatio="none" overflow="hidden">
    <image href="${housing}" width="1774" height="887"/></svg>`).join('');
const orange = `<filter id="orange" color-interpolation-filters="sRGB">
  <feColorMatrix type="matrix" values=".2126 .7152 .0722 0 0 .2126 .7152 .0722 0 0 .2126 .7152 .0722 0 0 0 0 0 1 0"/>
  <feComponentTransfer><feFuncR type="linear" slope=".08" intercept=".92"/>
  <feFuncG type="gamma" amplitude="1" exponent=".35" offset="0"/><feFuncB type="gamma" amplitude=".7" exponent="1.7" offset="0"/>
  </feComponentTransfer></filter>
  <clipPath id="cylinder"><path transform="translate(${left} -12.35) scale(${length / 1011.18} ${52.35 / 106}) translate(-381.41 -385)"
    d="M390 427.5H1384Q1391 427.5 1391 435V468Q1391 476 1384 476H390Q383 476 383 468V435Q383 427.5 390 427.5Z"/></clipPath>`;
const empty = slices;
const full = `${orange}${slices}<g clip-path="url(#cylinder)" filter="url(#orange)">${slices}</g>`;
const browser = await chromium.launch({
  executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', headless: true });
for (const [name, body] of [['title', title], ['bar-empty', empty], ['bar-full', full]]) {
  const page = await browser.newPage({ viewport: { width: width * d, height: 40 * d } });
  await page.setContent(`<html><body style="margin:0;background:transparent"><svg xmlns="http://www.w3.org/2000/svg"
    width="${width * d}" height="${40 * d}" viewBox="0 0 ${width} 40">${body}</svg></body></html>`);
  await page.waitForTimeout(100);
  await page.screenshot({ path: join(out, `${name}-${d}x.png`), omitBackground: true,
    clip: { x: 0, y: 0, width: width * d, height: 40 * d } });
  await page.close();
}
await browser.close();
