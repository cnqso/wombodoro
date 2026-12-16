#!/usr/bin/env python3
"""Re-render sounds/effects from synth.js.

    python3 tools/lanternfall/render.py     # then open http://localhost:8777

The page renders each effect with the browser's own Web Audio engine and posts the
samples back here, where they are levelled, trimmed and encoded to FLAC (needs ffmpeg).
The server exits by itself once the files are written.
"""
import array, http.server, math, pathlib, subprocess, sys, threading

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "sounds" / "effects"
RATE, SILENCE = 48000, 10 ** (-66 / 20)
# Phase chimes must cut through the ambience, so each is brought to full level on its own.
# Menu sounds share one gain, which keeps their balance with each other.
CHIME_PEAK, MENU_PEAK = 10 ** (-1 / 20), 10 ** (-7 / 20)
raw = {}

def is_chime(name):
    return name.startswith("heal") or name == "start"

def db(x):
    return 20 * math.log10(max(x, 1e-9))

def finish():
    peaks = {n: max(map(abs, s)) for n, s in raw.items()}
    menu_gain = MENU_PEAK / max(p for n, p in peaks.items() if not is_chime(n))
    lines = []
    for name, s in raw.items():
        gain = CHIME_PEAK / peaks[name] if is_chime(name) else menu_gain
        s = [v * gain for v in s]
        end = max(i for i, v in enumerate(s) if abs(v) > SILENCE) // 2 + 1
        fade = min(960, end)
        pcm = array.array("h")
        for i in range(end):
            k = min(1.0, (end - i) / fade) * 32767
            pcm.append(round(s[2 * i] * k)); pcm.append(round(s[2 * i + 1] * k))
        path = OUT / f"{name}.flac"
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "2", "-i", "-",
                        "-compression_level", "12", "-map_metadata", "-1", str(path)], input=pcm.tobytes(), check=True)
        lines.append(f"{name:9} {end / RATE:5.2f}s  peak {db(peaks[name] * gain):6.1f} dB  {path.stat().st_size // 1024:4} KB")
    return "\n".join(lines) + "\n"

class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **k):
        super().__init__(*a, directory=str(HERE), **k)
    def log_message(self, *a):
        pass
    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"] or 0))
        reply = ""
        if self.path.startswith("/raw/") and self.path[5:].isalnum():
            raw[self.path[5:]] = array.array("f", body)
        elif self.path == "/finish":
            reply = finish(); print(reply, flush=True)
            threading.Thread(target=self.server.shutdown).start()
        self.send_response(200); self.end_headers(); self.wfile.write(reply.encode())

if __name__ == "__main__":
    print("open http://localhost:8777", flush=True)
    http.server.ThreadingHTTPServer(("127.0.0.1", 8777), Handler).serve_forever()
