"""Benchmarks a running server: time to first audio, real-time factor, throughput under
concurrency, CPU use and peak memory. Standard library only.

    python3 bench/bench.py --url http://localhost:8000 --pid $(pgrep pocket-tts-serv) \
        --model english --sizes short,medium,long --concurrency 1,2,4
"""

import argparse
import http.client
import json
import os
import statistics
import threading
import time
import urllib.parse

TEXTS = {
    "en": {
        "short": "Hello, how are you today?",
        "medium": "The quick brown fox jumps over the lazy dog. Pocket TTS runs on a laptop CPU, "
        "faster than real time, and streams its audio while it speaks.",
        "long": " ".join(
            [
                "Once upon a time, in a small village at the edge of a great forest, there lived an old clockmaker.",
                "Every morning he opened his shop before sunrise and listened to the ticking of a hundred clocks.",
                "Children came to watch him work, and he told them stories about the stars and the sea.",
                "One winter, a stranger arrived with a broken watch that no one had been able to repair.",
                "The clockmaker worked on it for seven days and seven nights, until at last it began to tick again.",
                "The stranger smiled, thanked him, and disappeared into the snow, leaving only footprints behind.",
            ]
        ),
    },
    "fr": {
        "short": "Bonjour, comment allez-vous aujourd'hui ?",
        "medium": "Le renard brun rapide saute par-dessus le chien paresseux. Pocket TTS fonctionne sur "
        "le processeur d'un ordinateur portable, plus vite que le temps réel.",
        "long": " ".join(
            [
                "Il était une fois, dans un petit village au bord d'une grande forêt, un vieil horloger.",
                "Chaque matin, il ouvrait sa boutique avant le lever du soleil et écoutait le tic-tac de cent horloges.",
                "Les enfants venaient le regarder travailler, et il leur racontait des histoires sur les étoiles et la mer.",
                "Un hiver, un étranger arriva avec une montre cassée que personne n'avait pu réparer.",
                "L'horloger y travailla sept jours et sept nuits, jusqu'à ce qu'elle se remette enfin à battre.",
                "L'étranger sourit, le remercia, et disparut dans la neige, ne laissant que des traces de pas.",
            ]
        ),
    },
}


def speak(url, key, body):
    parsed = urllib.parse.urlparse(url)
    conn = http.client.HTTPConnection(parsed.hostname, parsed.port or 80, timeout=600)
    headers = {"Content-Type": "application/json"}
    if key:
        headers["Authorization"] = f"Bearer {key}"
    start = time.perf_counter()
    conn.request("POST", "/v1/audio/speech", json.dumps(body), headers)
    response = conn.getresponse()
    if response.status != 200:
        return {"status": response.status, "error": response.read()[:200].decode(errors="replace")}
    first = None
    size = 0
    while True:
        chunk = response.read1(65536) if hasattr(response, "read1") else response.read(4096)
        if not chunk:
            break
        if first is None:
            first = time.perf_counter() - start
        size += len(chunk)
    total = time.perf_counter() - start
    conn.close()
    audio = size / 2 / 24000
    return {"status": 200, "first": first, "total": total, "audio": audio}


def proc_stats(pid):
    if not pid:
        return None
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    ticks = os.sysconf("SC_CLK_TCK")
    cpu = (int(fields[11]) + int(fields[12])) / ticks
    rss = hwm = 0
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            if line.startswith("VmRSS:"):
                rss = int(line.split()[1]) // 1024
            if line.startswith("VmHWM:"):
                hwm = int(line.split()[1]) // 1024
    return cpu, rss, hwm


def pct(values, p):
    values = sorted(values)
    if not values:
        return float("nan")
    k = (len(values) - 1) * p
    lo = int(k)
    hi = min(lo + 1, len(values) - 1)
    return values[lo] + (values[hi] - values[lo]) * (k - lo)


def run(args, size, concurrency, repeat):
    text = TEXTS[args.lang][size]
    body = {"model": args.model, "voice": args.voice, "input": text, "response_format": "pcm"}
    results = []
    lock = threading.Lock()

    def worker():
        for _ in range(repeat):
            r = speak(args.url, args.key, body)
            with lock:
                results.append(r)

    before = proc_stats(args.pid)
    peak_rss = [before[1] if before else 0]
    stop = threading.Event()

    def sampler():
        while not stop.is_set():
            s = proc_stats(args.pid)
            if s:
                peak_rss[0] = max(peak_rss[0], s[1])
            time.sleep(0.1)

    sampling = threading.Thread(target=sampler)
    sampling.start()
    start = time.perf_counter()
    threads = [threading.Thread(target=worker) for _ in range(concurrency)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    wall = time.perf_counter() - start
    stop.set()
    sampling.join()
    after = proc_stats(args.pid)
    ok = [r for r in results if r["status"] == 200]
    failed = len(results) - len(ok)
    audio = sum(r["audio"] for r in ok)
    row = {
        "lang": args.lang,
        "size": size,
        "concurrency": concurrency,
        "requests": len(results),
        "failed": failed,
        "first_p50_ms": round(pct([r["first"] for r in ok], 0.5) * 1000),
        "first_p95_ms": round(pct([r["first"] for r in ok], 0.95) * 1000),
        "rtf_mean": round(statistics.mean(r["audio"] / r["total"] for r in ok), 2) if ok else 0,
        "audio_s": round(audio, 1),
        "throughput": round(audio / wall, 2),
        "wall_s": round(wall, 2),
    }
    if before and after:
        row["cpu_cores"] = round((after[0] - before[0]) / wall, 1)
        row["rss_peak_mb"] = peak_rss[0]
    return row


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8000")
    parser.add_argument("--key", default=os.environ.get("API_KEY", ""))
    parser.add_argument("--pid", type=int, default=0)
    parser.add_argument("--model", default="english")
    parser.add_argument("--lang", default="en")
    parser.add_argument("--voice", default="alba")
    parser.add_argument("--sizes", default="short,medium,long")
    parser.add_argument("--concurrency", default="1")
    parser.add_argument("--repeat", type=int, default=3)
    parser.add_argument("--warmup", type=int, default=1)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    for _ in range(args.warmup):
        speak(args.url, args.key, {"model": args.model, "voice": args.voice, "input": "Warm up.", "response_format": "pcm"})
    rows = []
    for size in args.sizes.split(","):
        for c in [int(x) for x in args.concurrency.split(",")]:
            row = run(args, size, c, args.repeat)
            rows.append(row)
            print(json.dumps(row) if args.json else "  ".join(f"{k}={v}" for k, v in row.items()), flush=True)


if __name__ == "__main__":
    main()
