#!/usr/bin/env python3
"""Synthesise the looping ambience for the scenes that follow the session. No samples.

    uv run --with numpy tools/ambience/render.py      # needs ffmpeg

Everything is built on a circular timeline: noise is shaped in the frequency domain and
sounds that run past the end wrap to the start, so the loops have no seam.
"""
import pathlib, subprocess
import numpy as np

RATE = 44100
OUT = pathlib.Path(__file__).resolve().parents[2] / "sounds" / "tracks"
rng = np.random.default_rng(8)


class Loop:
    def __init__(self, seconds):
        self.n = int(seconds * RATE)
        self.seconds = seconds
        self.t = np.arange(self.n) / RATE
        self.out = np.zeros((self.n, 2))

    def noise(self, shape):
        """Circular noise; `shape` maps frequency in Hz to gain."""
        f = np.fft.rfftfreq(self.n, 1 / RATE)
        spec = shape(np.maximum(f, 1e-3)) * np.exp(2j * np.pi * rng.random(len(f)))
        x = np.fft.irfft(spec, self.n)
        return x / np.abs(x).max()

    def slow(self, low, high, beats=0.25):
        """A gentle random swell between two levels."""
        x = self.noise(lambda f: (f < beats) * (f > 1.01 / self.seconds * 0.5))
        x = (x - x.min()) / (x.max() - x.min())
        return low + (high - low) * x

    def whole(self, f):
        """Nearest frequency that fits the loop a whole number of times."""
        return round(f * self.seconds) / self.seconds

    def bed(self, left, right, gain=1.0):
        self.out += np.stack([left, right], 1) * gain

    def put(self, at, sound, gain=1.0, pan=0.0):
        i = (int(at * RATE) + np.arange(len(sound))) % self.n
        np.add.at(self.out, i, np.outer(sound, [np.cos((pan + 1) * np.pi / 4), np.sin((pan + 1) * np.pi / 4)]) * gain)

    def echo(self, taps):
        dry = self.out.copy()
        for delay, gain in taps:
            self.out += np.roll(dry[:, ::-1], int(delay * RATE), axis=0) * gain

    def save(self, name, rms_db):
        x = self.out - self.out.mean(0)
        x *= 10 ** (rms_db / 20) / np.sqrt((x ** 2).mean())
        x = np.tanh(x * 1.1) / 1.1
        pcm = (np.clip(x, -1, 1) * 32767).astype("<i2").tobytes()
        path = OUT / f"{name}.ogg"
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "2", "-i", "-",
                        "-c:a", "vorbis", "-strict", "-2", "-b:a", "112k", "-map_metadata", "-1", str(path)], input=pcm, check=True)
        print(f"{name:10} {self.seconds}s  peak {20 * np.log10(np.abs(x).max()):.1f} dB  {path.stat().st_size // 1024} KB")


def band(lo, hi, tilt=0.0):
    return lambda f: (1 / (1 + (lo / f) ** 4)) * (1 / (1 + (f / hi) ** 4)) * f ** tilt


def env(seconds, attack, decay):
    t = np.arange(int(seconds * RATE)) / RATE
    return t, np.minimum(t / attack, 1) * np.exp(-np.maximum(t - attack, 0) / decay)


def filtered(n, shape):
    f = np.fft.rfftfreq(n, 1 / RATE)
    x = np.fft.irfft(shape(np.maximum(f, 1)) * np.exp(2j * np.pi * rng.random(len(f))), n)
    return x / np.abs(x).max()


def burrow():
    """Close, dry earth: scratching claws, trickling soil, crickets far above."""
    a = Loop(24)
    a.bed(a.noise(band(40, 160, -0.8)) * a.slow(.7, 1), a.noise(band(40, 160, -0.8)) * a.slow(.7, 1), 0.34)
    a.bed(a.noise(band(300, 1400, -0.6)), a.noise(band(300, 1400, -0.6)), 0.035)
    at = 0.4
    while at < 23.4:
        for i in range(rng.integers(4, 8)):  # a burst of digging, left paw, right paw
            t, e = env(0.17, 0.018, 0.045)
            a.put(at + i * 0.21 + rng.normal(0, .012), filtered(len(t), band(500, 3200, -0.4)) * e, 0.30 * rng.uniform(.7, 1), 0.25 * (-1) ** i)
            t, e = env(0.2, 0.004, 0.05)
            a.put(at + i * 0.21, np.sin(2 * np.pi * (70 * t + 20 * np.exp(-t * 40) / 40)) * e, 0.26)
            for _ in range(rng.integers(3, 8)):  # crumbs landing
                t, e = env(0.03, 0.0008, 0.005)
                a.put(at + i * 0.21 + 0.10 + rng.exponential(.12), np.sin(2 * np.pi * rng.uniform(900, 3400) * t) * e, 0.05 * rng.random(), rng.uniform(-.7, .7))
        at += i * 0.21 + rng.uniform(1.1, 2.6)
    for pan, f, off in [(-.8, 4150, 0), (.75, 4620, .37)]:
        for k in np.arange(0, 24, 0.8):
            if rng.random() < .75:
                for j in range(3):
                    t, e = env(0.05, 0.008, 0.012)
                    a.put(k + off + j * 0.045, np.sin(2 * np.pi * f * t) * e, 0.018, pan)
    a.echo([(0.031, .20), (0.053, .13)])
    a.save("burrow", -27)


def train():
    """Two bogies over every rail joint, a steady chuff, and wind along the carriages."""
    a = Loop(24)
    a.bed(a.noise(band(35, 210, -0.7)) * a.slow(.75, 1), a.noise(band(35, 210, -0.7)) * a.slow(.75, 1), 0.60)
    a.bed(a.noise(band(350, 1500, -0.8)) * a.slow(.3, 1), a.noise(band(350, 1500, -0.8)) * a.slow(.3, 1), 0.10)

    def clack(at, gain, pan):
        t, e = env(0.13, 0.0015, 0.020)
        a.put(at, (filtered(len(t), band(250, 1900, -0.5)) * .8 + np.sin(2 * np.pi * 168 * t) * .8) * e, gain, pan)
        t, e = env(0.22, 0.004, 0.06)
        a.put(at, np.sin(2 * np.pi * 62 * t) * e, gain * .9, pan)
    beat = 1.2
    for k in range(int(24 / beat)):
        at = k * beat
        for d, g in [(0, .36), (.135, .30), (.46, .25), (.595, .21)]:
            clack(at + d + rng.normal(0, .003), g * rng.uniform(.85, 1), .25 if d < .4 else -.3)
    for k in range(int(24 / 0.3)):
        t, e = env(0.24, 0.035, 0.07)
        a.put(k * 0.3, filtered(len(t), band(280, 2300, -0.7)) * e, 0.10 if k % 4 else 0.15, -.1)
    for at in (9.1, 9.75):  # one far-off whistle per loop
        long = 0.42 if at < 9.5 else 1.5
        t = np.arange(int((long + 1) * RATE)) / RATE
        e = np.minimum(t / .07, 1) * np.where(t < long, 1, np.exp(-(t - long) / .17))
        x = sum(np.sin(2 * np.pi * f * t + 1.1 * np.sin(2 * np.pi * 5.2 * t)) / (i + 1.6) for i, f in enumerate([370, 440, 523, 659]))
        a.put(at, x * e, 0.030, .5)
    a.echo([(0.19, .16), (0.37, .09)])
    a.save("train", -26)


def deep():
    """Pressure hum, strings of bubbles, a sonar ping, and a whale somewhere."""
    a = Loop(32)
    a.bed(a.noise(band(30, 130, -0.9)) * a.slow(.6, 1, .15), a.noise(band(30, 130, -0.9)) * a.slow(.6, 1, .15), 0.62)
    a.bed(a.noise(band(180, 620, -1.1)) * a.slow(.2, 1), a.noise(band(180, 620, -1.1)) * a.slow(.2, 1), 0.16)
    for f, g, pan in [(55, .10, -.4), (82.5, .07, .4), (110.3, .035, 0)]:
        x = np.sin(2 * np.pi * a.whole(f) * a.t) * a.slow(.3, 1, .12)
        a.put(0, x, g, pan)
    at = 0.8
    while at < 31:
        pan, f = rng.uniform(-.7, .7), rng.uniform(380, 720)
        for i in range(rng.integers(3, 11)):
            t, e = env(0.10, 0.006, 0.022)
            up = f * rng.uniform(.8, 1.5)
            a.put(at + i * rng.uniform(.05, .11), np.sin(2 * np.pi * up * (t + 2.6 * t * t)) * e, 0.085 * rng.uniform(.4, 1), pan)
        at += rng.uniform(1.5, 4.2)
    for at in (3, 19):
        t, e = env(3.0, 0.006, 0.55)
        a.put(at, np.sin(2 * np.pi * 988 * t) * e, 0.034, .2)
    for at, a0, a1, long, pan in [(7.5, 196, 142, 3.0, -.6), (11.2, 150, 233, 2.2, -.5), (24.5, 174, 118, 3.6, .6)]:
        t = np.arange(int(long * RATE)) / RATE
        u = t / long
        f = a0 + (a1 - a0) * (3 * u ** 2 - 2 * u ** 3) + 5 * np.sin(2 * np.pi * 4.6 * t) * u
        ph = 2 * np.pi * np.cumsum(f) / RATE
        a.put(at, (np.sin(ph) + .35 * np.sin(2 * ph) + .12 * np.sin(3 * ph)) * np.sin(np.pi * u) ** 1.4, 0.075, pan)
    a.echo([(0.29, .42), (0.61, .30), (0.97, .20), (1.43, .12)])
    a.save("deep", -27)


def lanterns():
    """Harbour water, a murmur of people, and a few plucked notes in D misheberakh."""
    a = Loop(40)
    lap = lambda: a.noise(band(260, 1500, -0.9)) * a.slow(.15, 1, .55)
    a.bed(lap(), lap(), 0.26)
    a.bed(a.noise(band(45, 200, -0.8)), a.noise(band(45, 200, -0.8)), 0.14)
    murmur = lambda: a.noise(band(300, 800, -0.5)) * a.slow(.0, 1, 3.5) * a.slow(.3, 1, .2)
    a.bed(murmur(), murmur(), 0.045)
    scale = np.array([0, 2, 3, 6, 7, 9, 10, 12, 14, 15, 18])

    def pluck(at, step, gain, pan):
        f = 293.66 * 2 ** (scale[step] / 12)
        t, e = env(3.2, 0.002, 0.62)
        bend = 2 ** (np.exp(-t / .010) / 12)  # falls in from a half step above, like the menu tick
        ph = 2 * np.pi * np.cumsum(f * bend) / RATE
        x = sum(np.sin(ph * n * (1 + .0004 * n * n)) * np.exp(-t * n * 1.5) / n ** 1.25 for n in range(1, 8))
        a.put(at, x * e, gain, pan)
    phrases = [(1.0, [4, 5, 4, 3]), (7.6, [2, 3, 4]), (13.8, [7, 6, 5, 4, 3]), (21.2, [0, 2, 3, 4]), (27.6, [8, 7, 5, 6]), (34.0, [4, 3, 2, 0])]
    for at, notes in phrases:
        for i, s in enumerate(notes):
            pluck(at, s, 0.105 * rng.uniform(.7, 1), .3 * (-1) ** i)
            at += rng.choice([.42, .84, 1.26], p=[.45, .40, .15])
    t, e = env(6, 0.004, 1.7)
    for n, g in [(1, 1), (2.0, .5), (2.76, .32), (5.4, .14)]:  # the clock tower, once
        a.put(17.6, np.sin(2 * np.pi * 146.8 * n * t) * e * np.exp(-t * n * .3), 0.05 * g, -.5)
    a.echo([(0.23, .28), (0.47, .20), (0.81, .12)])
    a.save("lanterns", -28)


if __name__ == "__main__":
    for make in (burrow, train, deep, lanterns):
        make()
