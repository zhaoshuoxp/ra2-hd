// Summarize one VERA20K run (its spawn_result.json frame_cost traces) with the
// RA2 HD M4.1 statistics. Usage: node analyze.mjs RUN_DIR [--nominal-hz 62.5]
// Prints one JSON line.
import fs from 'node:fs';
import path from 'node:path';

const run = process.argv[2];
const hzAt = process.argv.indexOf('--nominal-hz');
const hz = hzAt > 0 ? Number(process.argv[hzAt + 1]) : 62.5;
const result = JSON.parse(fs.readFileSync(path.join(run, 'spawn_result.json'), 'utf8'));
const fc = result.frame_cost;
if (!fc) {
    console.log(JSON.stringify({ run: path.basename(run), error: 'no frame_cost', result: result.result, reason: result.reason ?? result.failure }));
    process.exit(0);
}
const iv = fc.trace_present_ms.filter(v => v > 0);
const total = iv.reduce((a, b) => a + b, 0);
const sorted = [...iv].sort((a, b) => a - b);
const rank = q => sorted[Math.max(0, Math.ceil(q * sorted.length) - 1)];
const slow = sorted.slice(-Math.ceil(sorted.length * 0.01));
const budget = 1000 / 60;
const sum = xs => xs.reduce((a, b) => a + b, 0);
// First 30 s (heaviest) and the rest.
let acc = 0, cut = iv.length;
for (let i = 0; i < iv.length; i++) { acc += iv[i]; if (acc >= 30000) { cut = i; break; } }
const fps = xs => xs.length / (sum(xs) / 1000);
const pop = fc.trace_population ?? [];
// A match decided before its leave frame (the dense scene is lost at about
// frame 6751) spins for a moment after the end, and each spin is counted as a
// near-zero tick (about 90,000 in a second). Only the ticks of the counted
// frames are kept: one per frame from first_frame to last_frame.
const span = fc.last_frame - fc.first_frame + 1;
const tickTrace = (fc.trace_tick_ms ?? []).slice(0, span);
const tickSorted = [...tickTrace].sort((a, b) => a - b);
const ticks = tickTrace.length ? tickTrace.length : fc.ticks;
const tickMean = tickTrace.length ? sum(tickTrace) / tickTrace.length : fc.tick_ms;
const tickP99 = tickTrace.length ? tickSorted[Math.max(0, Math.ceil(0.99 * tickSorted.length) - 1)] : fc.tick_p99_ms;
const r2 = v => Math.round(v * 100) / 100;
console.log(JSON.stringify({
    engine: 'vera20k', run: path.basename(run), frames: [fc.first_frame, fc.last_frame],
    population_min_median_max: pop.length ? [Math.min(...pop.map(p => p[1])),
        [...pop.map(p => p[1])].sort((a, b) => a - b)[Math.floor(pop.length / 2)], Math.max(...pop.map(p => p[1]))] : null,
    avg_fps: r2(fps(iv)), first30_fps: r2(fps(iv.slice(0, cut))), rest_fps: r2(fps(iv.slice(cut))),
    one_pct_low_fps: r2(1000 / (sum(slow) / slow.length)),
    p50_p95_p99_max_ms: [rank(0.5), rank(0.95), rank(0.99), sorted.at(-1)].map(r2),
    below60_pct: r2(100 * sum(iv.filter(v => v > budget + 0.35)) / total),
    stalls_ge_50ms: iv.filter(v => v >= 50).length,
    // Mean change between neighbouring picture intervals: uneven pacing,
    // which shows as judder even at a high average rate.
    pace_jitter_ms: r2(sum(iv.slice(1).map((v, i) => Math.abs(v - iv[i]))) / Math.max(1, iv.length - 1)),
    sim_throughput_pct: r2(100 * ticks / ((total / 1000) * hz)),
    tick_mean_p99_ms: [r2(tickMean), r2(tickP99)],
    main_thread_ms: r2(fc.draw_ms + fc.service_ms),
    pictures: fc.pictures, ticks, ticks_recorded: fc.ticks,
}));
