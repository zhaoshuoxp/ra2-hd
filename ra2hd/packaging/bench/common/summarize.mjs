// Side-by-side table of one results folder: RA2 HD runs (ra2hd-*/report.json)
// and VERA20K runs (vera.jsonl lines from analyze.mjs).
// Usage: node summarize.mjs RESULTS_DIR
import fs from 'node:fs';
import path from 'node:path';

const dir = process.argv[2];
const rows = [];
const pad = (v, n) => String(v).padStart(n);
for (const name of fs.readdirSync(dir).sort()) {
    const report = path.join(dir, name, 'report.json');
    if (!name.startsWith('ra2hd-') || !fs.existsSync(report)) continue;
    const r = JSON.parse(fs.readFileSync(report, 'utf8'));
    const s = r.summary;
    if (!s) { rows.push(`ra2hd   ${name.padEnd(30)} (no summary: ${r.status})`); continue; }
    const per = s.perSecond.map(p => typeof p === 'number' ? p : (p.fps ?? p.callbacks ?? 0));
    const avg = xs => xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : 0;
    const pop = (r.population ?? []).map(p => p[1]).sort((a, b) => a - b);
    rows.push(`ra2hd   ${name.slice(6).padEnd(30)} ${pad(s.callbackFps.toFixed(1), 7)} ${pad(avg(per.slice(0, 30)).toFixed(1), 7)} `
        + `${pad(s.onePercentLow.toFixed(1), 6)} ${pad(s.frameMs.p95.toFixed(1), 6)} ${pad(s.frameMs.p99.toFixed(1), 6)} `
        + `${pad(s.frameMs.max.toFixed(0), 6)} ${pad((s.longStalls ?? []).length, 5)} ${pad((100 * s.simulationRatio).toFixed(1), 6)} `
        + `${pad(pop.length ? pop[Math.floor(pop.length / 2)] : '-', 6)}  cpu ${(s.cpuUpdateMs.mean + s.cpuRenderSubmissionMs.mean + s.cpuSimulationMs.mean).toFixed(1)}`);
}
const vera = path.join(dir, 'vera.jsonl');
if (fs.existsSync(vera)) for (const line of fs.readFileSync(vera, 'utf8').split('\n').filter(Boolean)) {
    const v = JSON.parse(line);
    if (v.error) { rows.push(`vera20k ${v.run.padEnd(30)} (${v.error})`); continue; }
    const [, p95, p99, max] = v.p50_p95_p99_max_ms;
    rows.push(`vera20k ${v.run.replace(/-\d{8}-\d{6}$/, '').slice(5).padEnd(30)} ${pad(v.avg_fps.toFixed(1), 7)} ${pad(v.first30_fps.toFixed(1), 7)} `
        + `${pad(v.one_pct_low_fps.toFixed(1), 6)} ${pad(p95.toFixed(1), 6)} ${pad(p99.toFixed(1), 6)} ${pad(max.toFixed(0), 6)} `
        + `${pad(v.stalls_ge_50ms, 5)} ${pad(v.sim_throughput_pct.toFixed(1), 6)} ${pad(v.population_min_median_max?.[1] ?? '-', 6)}  `
        + `main ${v.main_thread_ms}, tick ${v.tick_mean_p99_ms[0]}, jitter ${v.pace_jitter_ms ?? '-'}`);
}
console.log(`engine  ${'run'.padEnd(30)} ${pad('avgFPS', 7)} ${pad('0-30s', 7)} ${pad('1%low', 6)} ${pad('p95', 6)} ${pad('p99', 6)} ${pad('max', 6)} ${pad('>=50', 5)} ${pad('sim%', 6)} ${pad('units', 6)}  cpu ms/frame`);
for (const row of rows) console.log(row);
