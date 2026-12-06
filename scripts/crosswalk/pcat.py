#!/usr/bin/env python3
"""Stream a URL to stdout through parallel 64 MB range requests, in order.

Each range is fetched with curl (which goes through the session's proxy),
retried on a short or failed read, and written out as soon as every earlier
range has been written."""
import os, subprocess, sys, tempfile, threading, time
from concurrent.futures import ThreadPoolExecutor

url = sys.argv[1]
workers = int(sys.argv[2]) if len(sys.argv) > 2 else 8
chunk = 64 << 20
head = subprocess.run(["curl", "-sSI", url], capture_output=True, text=True, check=True).stdout
size = int([l.split(":", 1)[1] for l in head.splitlines() if l.lower().startswith("content-length:")][-1])
ranges = [(s, min(s + chunk, size) - 1) for s in range(0, size, chunk)]
tmpdir = tempfile.mkdtemp(prefix="pcat-")

def fetch(i):
    start, end = ranges[i]
    path = os.path.join(tmpdir, str(i))
    for attempt in range(8):
        r = subprocess.run(["curl", "-sS", "--fail", "-r", f"{start}-{end}", "-o", path, url])
        if r.returncode == 0 and os.path.getsize(path) == end - start + 1:
            return path
        time.sleep(3 * (attempt + 1))
    raise SystemExit(f"pcat: range {start}-{end} failed")

out = sys.stdout.buffer
with ThreadPoolExecutor(workers) as pool:
    # Keep at most 2x workers ranges on disk ahead of the writer.
    futures = {}
    nxt = 0
    for i in range(len(ranges)):
        while len(futures) < 2 * workers and nxt < len(ranges):
            futures[nxt] = pool.submit(fetch, nxt)
            nxt += 1
        path = futures.pop(i).result()
        with open(path, "rb") as f:
            while block := f.read(1 << 20):
                out.write(block)
        os.remove(path)
out.flush()
os.rmdir(tmpdir)
