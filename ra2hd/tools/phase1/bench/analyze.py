#!/usr/bin/env python3
"""Summarize a phase-0 run with the RA2 HD M4.1 statistics.

Average FPS = intervals / summed duration; 1% low = 1000 / mean of the slowest
ceil(N*1%) intervals; nearest-rank quantiles; below-60 time with the contract's
0.35 ms tolerance; stalls >= 50 ms; simulation throughput against the nominal
tick rate.
Usage: analyze.py RUN_DIR [--nominal-hz 62.5]
"""
import json
import math
import sys


def nearest_rank(sorted_values, q):
    return sorted_values[max(0, math.ceil(q * len(sorted_values)) - 1)]


def main():
    run = sys.argv[1]
    hz = 62.5
    if '--nominal-hz' in sys.argv:
        hz = float(sys.argv[sys.argv.index('--nominal-hz') + 1])
    r = json.load(open(f'{run}/spawn_result.json'))
    fc = r['frame_cost']
    iv = [v for v in fc['trace_present_ms'] if v > 0]
    total = sum(iv)
    s = sorted(iv)
    slow = s[-math.ceil(len(s) * 0.01):]
    budget = 1000 / 60
    below_raw = sum(v for v in iv if v > budget)
    below_tol = sum(v for v in iv if v > budget + 0.35)
    stalls = [v for v in iv if v >= 50]
    # per-second bins
    bins, acc, count = [], 0.0, 0
    for v in iv:
        acc += v
        count += 1
        if acc >= 1000:
            bins.append(count)
            acc, count = acc - 1000, 0
    low_bins = sum(1 for b in bins if b < 59.5)
    consecutive_low = max((len(x) for x in ''.join('L' if b < 59.5 else '.' for b in bins).split('.')), default=0)
    ticks = fc['ticks']
    sim_seconds = total / 1000
    ts = sorted(fc['trace_tick_ms'])
    out = {
        'run': run.rstrip('/').split('/')[-1],
        'frames': [fc['first_frame'], fc['last_frame']],
        'fewest_mobile': fc['fewest_mobile'],
        'avg_fps': round(len(iv) / (total / 1000), 2),
        'one_pct_low_fps': round(1000 / (sum(slow) / len(slow)), 2),
        'p50_p95_p99_max_ms': [round(nearest_rank(s, q), 2) for q in (0.5, 0.95, 0.99)] + [round(s[-1], 2)],
        'below60_raw_pct': round(100 * below_raw / total, 2),
        'below60_tol_pct': round(100 * below_tol / total, 2),
        'stalls_ge_50ms': len(stalls),
        'bins': len(bins),
        'low_bins': low_bins,
        'longest_low_run_s': consecutive_low,
        'sim_throughput_pct': round(100 * ticks / (sim_seconds * hz), 2),
        'tick_mean_p99_max_ms': [round(fc['tick_ms'], 2), round(fc['tick_p99_ms'], 2), round(ts[-1], 2)],
        'main_thread_draw_ms': round(fc['draw_ms'], 2),
        'main_thread_service_ms': round(fc['service_ms'], 2),
        'lent_ticks': fc['lent_ticks'],
    }
    g = sorted(fc.get('trace_gpu_ms') or [])
    if g:
        out['gpu_mean_p50_p95_p99_max_ms'] = [round(sum(g) / len(g), 2)] + [
            round(nearest_rank(g, q), 2) for q in (0.5, 0.95, 0.99)] + [round(g[-1], 2)]
        out['gpu_samples'] = len(g)
    d = sorted(fc.get('trace_present_ms') or [])
    print(json.dumps(out, ensure_ascii=False))


if __name__ == '__main__':
    main()
