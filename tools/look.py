# /// script
# requires-python = ">=3.11"
# dependencies = ["imageio-ffmpeg", "pillow"]
# ///
"""Takes pictures or films scenes of the game on the graphics card, without a window.

    uv run tools/look.py pictures boss title,EYES=1 fight,SIZE=640x360
    uv run tools/look.py film duel home

Each job is a scene, with settings after commas: for pictures one of src/playthrough/measure.rs, for a film
one of src/playthrough/measure/film.rs. Another test than the usual one stands before a colon. The results go
to target/look, or $OUT: a folder of pictures for each job, or an mp4. $JOBS says how many run at once.
"""

import collections
import concurrent.futures
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

import imageio_ffmpeg
from PIL import Image

TESTS = {"pictures": "pictures_of", "film": "record_tour"}
LIMIT = 900


def build():
    """The program with the scenes in it."""
    command = ["cargo", "test", "--locked", "--features", "measure", "--no-run"]
    made = subprocess.run([*command, "--message-format=json-render-diagnostics"], stdout=subprocess.PIPE)
    if made.returncode:
        sys.exit("it does not build")
    for line in made.stdout.decode("utf-8").splitlines():
        note = json.loads(line) if line.startswith("{") else {}
        if note.get("executable") and note["profile"]["test"]:
            return note["executable"]
    sys.exit("no program")


def film(frames, to):
    """Twenty pictures a second."""
    command = [imageio_ffmpeg.get_ffmpeg_exe(), "-v", "error", "-y", "-f", "image2pipe", "-c:v", "ppm", "-r", "20"]
    command += ["-i", "-", "-c:v", "libx264", "-crf", "19", "-pix_fmt", "yuv420p", "-movflags", "+faststart", to]
    ffmpeg = subprocess.Popen(command, stdin=subprocess.PIPE)
    for _, picture in sorted(frames):
        ffmpeg.stdin.write(picture.read_bytes())
        picture.unlink()
    ffmpeg.stdin.close()
    if ffmpeg.wait():
        raise RuntimeError("ffmpeg failed")


def take(what, game, out, job):
    scene, *settings = job.split(",")
    test, _, scene = scene.rpartition(":")
    name = re.sub(r"[^A-Za-z0-9]+", "-", job)
    folder = out / name
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    world = {**os.environ, "CARD": "1", "PICTURES": str(folder), "SCENES": scene}
    world.update(setting.split("=", 1) for setting in settings)
    command = [game, test or TESTS[what], "--ignored", "--nocapture"]
    log = out / f"{name}.log"
    with log.open("wb") as to:
        played = subprocess.run(command, env=world, stdout=to, stderr=subprocess.STDOUT, timeout=LIMIT)
    if played.returncode:
        said = log.read_text("utf-8", "replace").splitlines()
        at = next((i for i, line in enumerate(said) if "panicked at" in line), -5)
        raise RuntimeError("\n".join(said[at:][:4]))
    films = collections.defaultdict(list)
    for picture in folder.glob("*.ppm"):
        numbered = re.fullmatch(r"(.*)-(\d+)", picture.stem) if what == "film" else None
        if numbered:
            films[numbered[1]].append((int(numbered[2]), picture))
        else:
            Image.open(picture).save(picture.with_suffix(".png"))
            picture.unlink()
    for of, frames in films.items():
        film(frames, str(out / (f"{name}.mp4" if len(films) == 1 else f"{name}-{of}.mp4")))
    count = len(list(folder.iterdir()))
    if not count:
        folder.rmdir()
    if not count and not films:
        raise RuntimeError("no pictures")
    return f"{count} pictures, {len(films)} films"


def main():
    what, *jobs = sys.argv[1:] or [""]
    if what not in TESTS or not jobs:
        sys.exit(__doc__)
    os.chdir(pathlib.Path(__file__).parent.parent)
    out = pathlib.Path(os.environ.get("OUT", "target/look")).absolute()
    out.mkdir(parents=True, exist_ok=True)
    game = build()
    failed = False
    with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", "3"))) as pool:
        taken = {pool.submit(take, what, game, out, job): job for job in dict.fromkeys(jobs)}
        for done in concurrent.futures.as_completed(taken):
            wrong = done.exception()
            failed |= wrong is not None
            print(f"{taken[done]}: {f'FAILED {wrong}' if wrong else done.result()}", flush=True)
    print(out)
    sys.exit(failed)


main()
