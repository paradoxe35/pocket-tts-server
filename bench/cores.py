"""Prints N CPUs of this process's affinity list, one per physical core, for taskset."""
import os
import sys

n = int(sys.argv[1])
seen, picked = set(), []
for cpu in sorted(os.sched_getaffinity(0)):
    base = f"/sys/devices/system/cpu/cpu{cpu}/topology"
    try:
        core = (open(f"{base}/physical_package_id").read().strip(), open(f"{base}/core_id").read().strip())
    except OSError:
        core = ("0", str(cpu))
    if core not in seen:
        seen.add(core)
        picked.append(cpu)
if len(picked) < n:
    picked += [c for c in sorted(os.sched_getaffinity(0)) if c not in picked]
print(",".join(map(str, picked[:n])))
