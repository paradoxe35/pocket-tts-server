"""Floods a server with many concurrent speech requests and checks it stays healthy: /health
answers fast throughout, every request either succeeds or is refused with a clean 429 carrying
Retry-After, and the server's CPU use stays within its budget.

    python3 tests/flood.py --url http://localhost:8000 --requests 50 --pid <server pid> --cpu-budget 4
"""

import argparse
import concurrent.futures
import http.client
import json
import os
import threading
import time
import urllib.parse


def speech(url, key, i):
    parsed = urllib.parse.urlparse(url)
    conn = http.client.HTTPConnection(parsed.hostname, parsed.port, timeout=600)
    headers = {"Content-Type": "application/json"}
    if key:
        headers["Authorization"] = f"Bearer {key}"
    body = {"model": "tts-1", "voice": "alloy", "response_format": "pcm", "input": f"This is request number {i}. It says a full sentence or two, to keep the server busy."}
    start = time.perf_counter()
    conn.request("POST", "/v1/audio/speech", json.dumps(body), headers)
    r = conn.getresponse()
    data = r.read()
    out = {"status": r.status, "seconds": time.perf_counter() - start, "retry_after": r.getheader("Retry-After")}
    if r.status == 200:
        out["audio"] = len(data) / 48000
    else:
        out["error"] = json.loads(data)["error"]
    return out


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--url", default="http://localhost:8000")
    p.add_argument("--key", default=os.environ.get("API_KEY", ""))
    p.add_argument("--requests", type=int, default=50)
    p.add_argument("--pid", type=int, default=0)
    p.add_argument("--cpu-budget", type=float, default=0)
    args = p.parse_args()
    parsed = urllib.parse.urlparse(args.url)

    health_times, cpu_samples, stop = [], [], threading.Event()

    def watch():
        ticks = os.sysconf("SC_CLK_TCK")
        last = None
        while not stop.is_set():
            t0 = time.perf_counter()
            conn = http.client.HTTPConnection(parsed.hostname, parsed.port, timeout=10)
            conn.request("GET", "/health")
            body = json.loads(conn.getresponse().read())
            health_times.append((time.perf_counter() - t0, body["queue"]["active"], body["queue"]["queued"]))
            if args.pid:
                with open(f"/proc/{args.pid}/stat") as f:
                    fields = f.read().rsplit(")", 1)[1].split()
                cpu = (int(fields[11]) + int(fields[12])) / ticks
                now = time.perf_counter()
                if last:
                    cpu_samples.append((cpu - last[0]) / (now - last[1]))
                last = (cpu, now)
            time.sleep(0.5)

    watcher = threading.Thread(target=watch)
    watcher.start()
    start = time.perf_counter()
    with concurrent.futures.ThreadPoolExecutor(args.requests) as pool:
        results = list(pool.map(lambda i: speech(args.url, args.key, i), range(args.requests)))
    wall = time.perf_counter() - start
    stop.set()
    watcher.join()

    ok = [r for r in results if r["status"] == 200]
    busy = [r for r in results if r["status"] == 429]
    other = [r for r in results if r["status"] not in (200, 429)]
    worst_health = max(t for t, _, _ in health_times)
    summary = {
        "requests": len(results),
        "ok": len(ok),
        "rejected_429": len(busy),
        "other_errors": len(other),
        "all_429_have_retry_after": all(r["retry_after"] for r in busy),
        "all_429_openai_shape": all(r["error"].get("message") and r["error"].get("type") for r in busy),
        "wall_s": round(wall, 1),
        "audio_s": round(sum(r["audio"] for r in ok), 1),
        "health_max_ms": round(worst_health * 1000),
        "health_p50_ms": round(sorted(t for t, _, _ in health_times)[len(health_times) // 2] * 1000),
        "max_active": max(a for _, a, _ in health_times),
        "max_queued": max(q for _, _, q in health_times),
    }
    if cpu_samples:
        summary["cpu_cores_max"] = round(max(cpu_samples), 1)
        summary["cpu_cores_mean"] = round(sum(cpu_samples) / len(cpu_samples), 1)
    print(json.dumps(summary))
    healthy = not other and worst_health < 1.0 and summary["all_429_have_retry_after"] and summary["all_429_openai_shape"]
    if args.cpu_budget and cpu_samples:
        healthy = healthy and summary["cpu_cores_mean"] <= args.cpu_budget + 1.0
    raise SystemExit(0 if healthy else 1)


if __name__ == "__main__":
    main()
