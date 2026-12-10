#!/usr/bin/env python3
"""Phase-3 W4: turn a route file into a trainer step script.

A route file holds one `<frame>:<step>` per line (blank lines and `#`
comments are skipped; a line may also hold several steps separated by
commas). The test switch runs steps in the order written, so this sorts
them by frame, keeping the written order for steps on the same frame, and
prints them joined with commas, ready for `SCRIPT=` of run_mission.sh.

Usage: route_steps.py <route file>
"""
import sys


def steps(path):
    found = []
    for line in open(path):
        line = line.split('#', 1)[0].strip()
        if not line:
            continue
        for step in line.split(','):
            step = step.strip()
            if step:
                frame, _, rest = step.partition(':')
                found.append((int(frame), len(found), f"{int(frame)}:{rest}"))
    return [step for _, _, step in sorted(found)]


if __name__ == '__main__':
    print(','.join(steps(sys.argv[1])))
