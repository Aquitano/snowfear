"""Makes the sounds in assets/sound that are calculated, or mixed from the recordings beside them.

    mise x uv@latest -- uv run --with numpy --with soundfile assets/sound/sounds.py

It also writes the volumes into assets/sound/list.json, where every sound has its entry.
"""

import io
import json
import subprocess
from pathlib import Path

import numpy as np
import soundfile

RATE = 32_000
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/sound"
# The recordings as they were before this script replaced some of them.
BEFORE = "76d7ef7"


def recording(name, start=0.0, end=None, rate=1.0):
    path = f"{BEFORE}:assets/sound/{name}.flac"
    data = subprocess.run(["git", "show", path], cwd=ROOT, capture_output=True, check=True).stdout
    wave = soundfile.read(io.BytesIO(data))[0]
    wave = wave[int(start * RATE) : None if end is None else int(end * RATE)]
    at = np.arange(0, len(wave) - 1, rate)
    return np.interp(at, np.arange(len(wave)), wave)


def clock(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def noise(seed, count):
    return np.random.default_rng(seed).uniform(-1, 1, count)


def between(wave, low, high, steep=4):
    """Keeps what lies between two pitches."""
    size = 2 * len(wave)
    hz = np.fft.rfftfreq(size, 1 / RATE) + 1e-9
    keep = 1 / np.sqrt(1 + (low / hz) ** (2 * steep)) / np.sqrt(1 + (hz / high) ** (2 * steep))
    return np.fft.irfft(np.fft.rfft(wave, size) * keep, size)[: len(wave)]


def dip(wave, hz, octaves, left):
    """Takes a stretch out of the middle, until only this share of it is left."""
    size = 2 * len(wave)
    at = np.fft.rfftfreq(size, 1 / RATE) + 1e-9
    keep = 1 - (1 - left) * np.exp(-((np.log2(at / hz) / octaves) ** 2))
    return np.fft.irfft(np.fft.rfft(wave, size) * keep, size)[: len(wave)]


def pluck(t, attack, decay):
    return np.minimum(t / attack, 1) * np.exp(-np.maximum(t - attack, 0) / decay)


def swell(t, seconds):
    return np.sin(np.pi * np.clip(t / seconds, 0, 1))


def strike(modes):
    """Something solid that is hit. Each mode is a pitch, how long it rings and how loud."""
    t = clock(7 * max(decay for _, decay, _ in modes))
    ring = sum(gain * np.exp(-t / decay) * np.sin(2 * np.pi * hz * t) for hz, decay, gain in modes)
    return ring * np.minimum(t * 1500, 1)


def thud(hz, decay):
    t = clock(6 * decay)
    sweep = hz * (t + 0.02 * (1 - np.exp(-t / 0.02)))
    body = np.sin(2 * np.pi * sweep)
    body += 0.4 * np.sin(2 * np.pi * sweep * 2.03) * np.exp(-t / decay)
    return np.tanh(body * 1.8) * pluck(t, 0.003, decay)


def hiss(seed, seconds, low, high, envelope):
    t = clock(seconds)
    return between(noise(seed, len(t)), low, high, 2) * envelope(t)


def layer(*parts):
    """Each part is where it starts, how loud it peaks, and the sound."""
    length = max(int(start * RATE) + len(wave) for start, _, wave in parts)
    mixed = np.zeros(length)
    for start, gain, wave in parts:
        at = int(start * RATE)
        mixed[at : at + len(wave)] += gain * wave / np.abs(wave).max()
    return mixed


def hall(wave, seconds, high, wet, seed=90):
    t = clock(seconds)
    room = between(noise(seed, len(t)) * np.exp(-6.9 * t / seconds), 120, high, 1)
    size = len(wave) + len(room)
    back = np.fft.irfft(np.fft.rfft(wave, size) * np.fft.rfft(room, size), size)
    back *= wet * np.abs(wave).max() / np.abs(back).max()
    back[: len(wave)] += wave
    return back


def loudest(wave):
    """The loudest 40 milliseconds. Small speakers and ears both miss the deepest part."""
    heard = between(np.pad(wave, (0, 1280)), 140, 15_000, 2)
    power = np.convolve(heard**2, np.ones(1280) / 1280, "valid")
    return np.sqrt(power.max())


def finish(name, decibels, *takes):
    """Saves the versions of a sound, and writes down the volume that makes it so loud in the game."""
    waves = []
    for wave in takes:
        wave = between(wave, 28, 15_500, 2)
        quiet = np.abs(wave) < np.abs(wave).max() * 0.0006
        wave = wave[: len(wave) - np.argmin(quiet[::-1])]
        fade = min(len(wave) // 4, 640)
        wave[-fade:] *= np.linspace(1, 0, fade)
        waves.append(wave / loudest(wave))
    level = 0.7 / max(np.abs(wave).max() for wave in waves)
    for n, wave in enumerate(waves, 1):
        soundfile.write(OUT / f"{name}_{n}.flac", wave * level, RATE, subtype="PCM_16")
    # Half of the power goes to each side, and the mixer turns everything up by 1.4.
    volume = round(10 ** (decibels / 20) / (level * np.sqrt(0.5) * 1.4), 3)
    notes = json.loads((OUT / "list.json").read_text())
    entry = next(entry for entry in notes["sounds"] if entry["name"] == name)
    entry["volume"] = volume
    entry["files"] = [f"{name}_{n}.flac" for n in range(1, len(waves) + 1)]
    (OUT / "list.json").write_text(json.dumps(notes, indent=1, ensure_ascii=False) + "\n")
    print(f"{name:16} {len(waves)} x {len(waves[0]) / RATE:.2f} s  volume {volume}")


def friction(seed, seconds, low, high, attack=0.004):
    """Fibre or metal sliding, with a different grain on each take."""
    t = clock(seconds)
    grit = np.interp(t, np.linspace(0, seconds, 14), 0.6 + 0.4 * noise(seed, 14))
    return hiss(seed + 500, seconds, low, high, lambda s: grit * pluck(s, attack, seconds / 4))


def pawl(seed, heavy=1):
    """The tooth hits its stop, rebounds and is caught by a spring."""
    return layer(
        (0, 0.95, friction(seed, 0.072, 220, 2100, 0.0015)),
        (0, 0.82, thud(135 / heavy, 0.018 * heavy)),
        (0.008, 0.4, friction(seed + 20, 0.036, 1200, 5600, 0.0007)),
        (0.029 * heavy, 0.32, friction(seed + 44, 0.061, 290, 1300)),
    )


def workshop():
    """Only pressure, short impacts and friction. The motor speeds up under load."""
    lead = friction(20, 1.28, 72, 560, 0.18)
    drag = friction(22, 1.06, 300, 2400, 0.15)
    teeth = [(0.05 + 0.128 * n - 0.003 * n**2, 0.45 + 0.1 * (n % 3), pawl(10 + n)) for n in range(12)]
    winch = layer((0, 1.4, lead), (0.13, 0.65, drag), *teeth, (1.09, 1.1, thud(63, 0.06)))
    finish("winch", -15, hall(winch, 0.35, 1200, 0.12))
    finish("dropped_in", -21, *(layer((0, 1, thud(hz, 0.045)), (0, 0.55, pawl(n, 1.4)))
                                  for n, hz in enumerate([112, 118, 107])))
    for i, mode in enumerate(["calm", "quick", "hot", "last"]):
        piston = friction(35 + i, [0.19, 0.16, 0.12, 0.25][i], 620, 2500 + i * 400, 0.009)
        finish(f"part_{mode}", -22 + i, layer((0, 1, pawl(31 + i, 1 - i * 0.07)), (0.02, 0.4, piston)))

    def burst(n, length):
        exhaust = friction(n, length, 210, 3900, 0.028)
        return layer((0, 1, thud(48 + n % 8, 0.089)), (0, 0.65, friction(n+50, 0.2, 95, 750)),
                     (0.025, 0.45, exhaust), (0.124, 0.34, pawl(n, 1.22)))

    finish("boom", -13.5, *(hall(burst(n, 0.61), 0.68, 2100, 0.2) for n in (71, 72, 73)))
    finish("built", -16, layer((0, 1, pawl(50)), (0.12, 0.8, pawl(53, 1.4)),
                                (0.13, 0.55, friction(54, 0.82, 280, 1900, 0.09)),
                                (0.38, 0.82, thud(62, 0.085))))
    finish("level_up", -16, layer((0, 1, burst(57, 0.52)), (0.18, 0.85, pawl(58, 0.73)),
                                  (0.265, 0.68, pawl(59, 0.88))))
    finish("lamps_catch", -19, layer((0, 1, pawl(60, 0.74)), (0.02, 0.58, friction(60, 0.46, 120, 4200, 0.04))))
    finish("found", -18, layer((0, 0.92, friction(61, 0.25, 300, 1500, 0.03)), (0.04, 0.8, pawl(62)),
                               (0.17, 1, thud(105, 0.047)), (0.18, 0.46, friction(63, 0.39, 210, 4600, 0.04))))
    finish("menu_confirm", -26, layer((0, 1, thud(135, 0.023)), (0, 0.65, friction(64, 0.10, 360, 3100))))
    finish("stamps", -16, *(layer((0, 0.6, pawl(n)), (0.075, 0.45, friction(n, 0.35, 130, 3200, 0.07)),
                                  (0.23, 1, burst(n + 51, 0.39)), (0.54, 0.36, pawl(n + 10, 1.2))) for n in (11, 12)))
    finish("hits_iron", -19, *(layer((0, 1.2, pawl(n, 1.1)), (0.018, 0.54, friction(n, 0.18, 1100, 5400)),
                                     (0.067, 0.43, thud(96, 0.046))) for n in (81, 82, 83)))
    finish("shot_saw", -15, *(layer((0, 1, burst(n, 0.32)), (0.014, 0.7, friction(n, 0.28, 630, 5500, 0.04)))
                               for n in (27, 28, 29)))


def hurt():
    def blow(n, hz):
        dull = between(recording(f"flesh_{n}"), 30, 420, 3)
        return layer((0, 1, thud(hz, 0.06)), (0, 0.6, dull))

    def puff(start, end, rate, attack, decay, seed):
        # Real breath. Nothing in it moves up or down, so that no word comes out.
        breath = recording("shiver_1", start, end, rate)
        t = np.arange(len(breath)) / RATE
        strain = 1 - 0.55 * np.exp(-t / 0.05) * (0.5 + 0.5 * np.sign(np.sin(2 * np.pi * 88 * t)))
        grain = 1 + 0.25 * noise(seed, len(t) // 160 + 1).repeat(160)[: len(t)]
        return breath * strain * grain * pluck(t, attack, decay)

    out = puff(0.02, 0.21, 0.92, 0.006, 0.07, 31)
    # In through the teeth, sharp, and held.
    teeth = between(recording("shiver_1", 0.2, 0.33, 1.12), 1900, 9000, 2)
    t = np.arange(len(teeth)) / RATE
    teeth = teeth * np.minimum(t / 0.05, 1) * np.clip((t[-1] - t) / 0.012, 0, 1)
    first, second = puff(0.32, 0.43, 0.85, 0.004, 0.03, 33), puff(0.44, 0.56, 0.85, 0.01, 0.045, 34)
    finish(
        "grabbed",
        -17.5,
        layer((0, 1, blow(1, 74)), (0.03, 1.1, out)),
        layer((0, 1, blow(2, 69)), (0.05, 0.75, teeth)),
        layer((0, 1, blow(3, 79)), (0.025, 1.0, first), (0.13, 0.75, second)),
    )


def bag():
    def material(kind, seed):
        if kind == "coal":
            crumbs = [(i**1.4 * 0.018, 0.48 / (i + 1), friction(15 + seed + i, 0.055, 400, 2200))
                      for i in range(1, 6)]
            return layer((0, 0.95, thud(94 + seed, 0.03)), (0, 1, friction(100+seed, 0.094, 160, 1400)), *crumbs)
        if kind == "wood":
            return layer((0, 0.9, thud(172 - seed * 5, 0.029)), (0, 1, friction(seed, 0.087, 180, 1180)),
                         (0.022, 0.42, friction(seed + 12, 0.06, 510, 2500)))
        return layer((0, 0.91, pawl(150 + seed)), (0.061, 0.6, friction(130 + seed, 0.065, 740, 4100)))

    cloth = [friction(100 + n, 0.21, 100, 1750, 0.018) for n in range(3)]
    finish("taken", -22, *(layer((0, 1, wave), (0.016, 0.57, thud(122, 0.032))) for wave in cloth))
    for kind, loud in (("coal", -18.5), ("wood", -19), ("iron", -21)):
        grain = [material(kind, n) for n in range(3)]
        finish(f"stowed_{kind}", loud, *(layer((0, 1, hit), (0, 0.5, thud(hz, 0.029)))
                                          for hit, hz in zip(grain, (152, 144, 160))))
        finish(f"bagged_{kind}", loud - 7.5, *(layer((0, 0.8, hit), (0, 0.86, wave))
                                                for hit, wave in zip(grain, cloth)))
    finish("emptied", -18, *(layer((0.07, 0.74, friction(n, 0.155, 140, 480)), (0.12, 1, thud(hz, 0.061)),
                                   (0.125, 0.52, pawl(n, 1.45))) for n, hz in ((16, 104), (17, 95))))
    finish("ember_taken", -22, *(layer((0, 1, friction(n + 61, 0.22, 430, 4100, 0.04)),
                                       (0.04, 0.75, thud(140 - n, 0.021))) for n in (15, 20)))


def ice():
    t = clock(0.9)
    shards = np.random.default_rng(50)
    falling = []
    for _ in range(46):
        at = 0.16 + 1.7 * shards.random() ** 1.6
        hz = shards.uniform(1500, 5200)
        piece = strike([(hz, 0.03, 1), (hz * 1.47, 0.02, 0.6), (hz * 2.09, 0.012, 0.4)])
        falling.append((at, shards.uniform(0.04, 0.2) * (1.3 - at / 2), piece))
    crack = hiss(51, 0.5, 500, 9000, lambda t: pluck(t, 0.0006, 0.03) + 0.5 * pluck(np.maximum(t - 0.07, 0), 0.001, 0.05))
    warmth = hiss(52, 2.2, 900, 5200, lambda t: 0.6 * swell(t, 2.2) ** 1.5)
    burst = layer(
        (0, 1, thud(43, 0.26)),
        (0, 0.6, thud(82, 0.11)),
        (0, 0.75, crack),
        (0.004, 0.8, recording("glass_breaks_1", rate=0.42)),
        (0.09, 0.5, recording("glass_breaks_1", rate=0.7)),
        (0.02, 0.35, recording("far_ice_1", 0.08, rate=0.8)),
        (0.3, 0.07, warmth),
        *falling,
    )
    finish("ice_breaks", -11.5, np.tanh(1.4 * hall(burst, 1.8, 3500, 0.25)))


def radiator():
    # Liquid behind the panel and water gathering in the ribs.
    takes = []
    for n in (1, 2, 3):
        drops = np.random.default_rng(60 + n)
        water = []
        for k in range(7):
            hz, long = drops.uniform(260, 620), drops.uniform(0.03, 0.06)
            t = clock(long * 4)
            bubble = np.sin(2 * np.pi * hz * (t + 3 * t**2)) * pluck(t, 0.004, long * 0.6)
            water.append((0.05 + 0.045 * k + drops.uniform(0, 0.025), drops.uniform(0.12, 0.34), bubble))
        ribs = strike([(171, 0.09, 1), (418, 0.07, 0.5), (1890, 0.03, 0.18), (2730, 0.025, 0.14)])
        iron = pawl(200 + n, 0.95)
        rush = hiss(70 + n, 0.42, 350, 1500, lambda t: swell(t, 0.42))
        blow = [(0, 1, ribs), (0, 0.55, iron), (0, 0.7, thud(96, 0.05))]
        takes.append(layer(*blow, (0.03, 0.13, rush), *water))
    finish("radiator_fills", -19, *takes)


def rest():
    breath = hiss(80, 1.1, 300, 1500, lambda t: pluck(t, 0.14, 0.26))
    wave = layer(
        (0, 0.8, between(recording("look_at_1"), 80, 5000)),
        (0.16, 0.9, thud(92, 0.05)),
        (0.2, 0.45, between(recording("creak_2"), 80, 1800)),
        (0.55, 0.26, breath),
    )
    finish("rests", -25, wave)


def counts():
    # A counter in a tin box: the click of the tube, and the box around it.
    takes = []
    for n, hz in enumerate([2150, 2420, 1980, 2280], 1):
        click = hiss(90 + n, 0.02, 1200, 9000, lambda t: pluck(t, 0.0002, 0.0014))
        box = strike([(hz, 0.004, 1), (hz * 1.62, 0.003, 0.5), (430 + 20 * n, 0.007, 0.35)])
        takes.append(layer((0, 1, click), (0, 0.6, box)))
    finish("counts", -24, *takes)


def lift_bell():
    bell = strike([(764, 0.22, 1), (1540, 0.14, 0.42), (2152, 0.06, 0.25)])
    finish("lift_bell", -23, layer((0, 0.48, pawl(67)), (0.065, 1, bell)))


def alarm():
    # One long call of a tired horn, which nobody has heard for years.
    t = clock(1.7)
    hz = 233 * (1 - 0.06 * np.exp(-t / 0.12) - 0.05 * np.maximum(t - 1.2, 0))
    turn = 2 * np.pi * np.cumsum(hz) / RATE
    reed = np.tanh(3 * (np.sin(turn) + 0.6 * np.sin(2 * turn + 0.4) + 0.5 * np.sin(1.189 * turn)))
    horn = between(reed, 250, 2600) * np.clip(t / 0.05, 0, 1) * np.clip((1.45 - t) / 0.2, 0, 1)
    finish("alarm", -23, hall(horn, 1.6, 2200, 0.35))


def power_dies():
    # The hum sinks and the relays fall, one after the other.
    t = clock(2.4)
    hz = 100 * np.exp(-t / 1.1) + 22
    turn = 2 * np.pi * np.cumsum(hz) / RATE
    hum = (np.sin(turn) + 0.5 * np.sin(2 * turn) + 0.3 * np.sin(3 * turn)) * np.exp(-t / 0.9)
    relays = [(at, 0.5, strike([(310, 0.03, 1), (870, 0.02, 0.6), (2100, 0.01, 0.4)])) for at in (0.02, 0.3, 0.52, 0.7)]
    finish("power_dies", -14, hall(layer((0, 1, thud(48, 0.2)), (0, 0.6, hum), *relays), 1.6, 2600, 0.25))


def throat():
    # A lamp on a wire and somebody's breath, drawn past the open side of a car.
    takes = []
    for n, hz in enumerate([196.0, 185.0], 1):
        t = clock(2.6)
        falls = hz * (1.06 - 0.12 / (1 + np.exp(-(t - 1.2) / 0.12)))
        hum = np.sin(2 * np.pi * np.cumsum(falls) / RATE) + 0.4 * np.sin(4.02 * np.pi * np.cumsum(falls) / RATE)
        near = np.exp(-(((t - 1.2) / 0.42) ** 2))
        breath = np.interp(np.linspace(0, 1, len(t)), np.linspace(0, 1, len(recording("shiver_1"))), recording("shiver_1"))
        air = hiss(110 + n, 2.6, 220, 1400, lambda t: np.exp(-(((t - 1.2) / 0.35) ** 2)))
        takes.append(hall(layer((0, 0.7, hum * near), (0, 0.8, air), (0, 0.5, breath * near)), 1.6, 1800, 0.35))
    finish("lamp_passes", -19, *takes)
    out = hiss(120, 2.4, 90, 2400, lambda t: swell(t, 2.4) ** 2)
    finish("throat_opens", -15, hall(layer((0, 1, out), (0.9, 0.8, thud(52, 0.2))), 2.0, 2200, 0.3))


def rider():
    # Right behind the ear: in, held, and out again, lower than anybody breathes.
    takes = []
    for n, rate in enumerate([0.62, 0.55], 1):
        breath = between(recording("shiver_1", rate=rate), 160, 3800, 2)
        t = np.arange(len(breath)) / RATE
        rattle = 1 - 0.5 * (0.5 + 0.5 * np.sign(np.sin(2 * np.pi * (23 + 3 * n) * t)))
        takes.append(layer((0, 1, breath * rattle * swell(t, t[-1])), (0.1, 0.25, hiss(130 + n, 0.9, 300, 1100, lambda t: swell(t, 0.9)))))
    finish("rider_breathes", -23, *takes)
    fat = hiss(140, 1.9, 1800, 9000, lambda t: swell(t, 1.9) ** 0.6 * (0.6 + 0.4 * noise(141, len(t) // 400 + 1).repeat(400)[: len(t)]))
    finish("rider_burns", -21, layer((0, 1, fat), (0.05, 0.4, recording("shiver_1", rate=1.5))))
    cry = recording("roars_1", rate=1.7)
    finish("rider_falls", -14, layer((0, 1, cry), (0.18, 0.9, recording("flesh_2")), (0.2, 0.8, thud(70, 0.08))))


def window():
    # A nail catches as it slides down the pane.
    takes = []
    for n, rate in enumerate([0.78, 0.88], 1):
        drag = between(recording(f"strain_{n}", rate=rate), 450, 4600)
        t = np.arange(len(drag)) / RATE
        slip = 0.65 + 0.35 * np.sin(2 * np.pi * (48 * t - 38 * t**2))
        rub = hiss(160 + n, 0.38, 950, 5200, lambda t: swell(t, 0.38) ** 2)
        takes.append(layer((0, 1, drag * slip * swell(t, t[-1])), (0, 0.32, rub)))
    finish("scrapes_glass", -29, *takes)

    # The first tap alone, with the pane bouncing against the frame.
    knock = recording("knocks_1", end=0.19, rate=0.86)
    pane = strike([(580, 0.027, 1), (1620, 0.02, 0.7), (3570, 0.011, 0.4)])
    loose = [(at, gain, pane) for at, gain in [(0.045, 0.38), (0.101, 0.25), (0.14, 0.12)]]
    finish("frame_rattles", -19, layer((0, 1, knock), (0, 0.55, thud(115, 0.05)), *loose))


def lying_fire():
    # All the warmth goes at once: a string that is let down, and air sucked in through the teeth.
    t = clock(1.5)
    falls = 330 * np.exp(-t * 1.1)
    string = np.sin(2 * np.pi * np.cumsum(falls) / RATE) * pluck(t, 0.02, 0.4)
    teeth = recording("shiver_1", rate=0.9)
    finish("needle_falls", -18, layer((0, 0.8, string), (0.05, 0.9, teeth), (0, 0.6, thud(58, 0.12))))
    shatter = layer(
        (0, 1, recording("glass_breaks_1", rate=0.8)),
        (0.05, 0.6, recording("far_ice_1", 0.08, rate=1.2)),
        (0.1, 0.5, hiss(150, 1.4, 200, 1500, lambda t: swell(t, 1.4) ** 2)),
    )
    finish("cold_fire_breaks", -14, hall(shatter, 1.2, 4500, 0.25))


if __name__ == "__main__":
    for make in (workshop, hurt, bag, ice, radiator, rest, counts, lift_bell, alarm, power_dies, throat, rider, window, lying_fire):
        make()
