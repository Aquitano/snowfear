#!/usr/bin/env bash
# Plays the desktop game on a virtual screen of 1280x720 and saves pictures.
# usage: shoot.sh <game file> <plan file> <folder for pictures> <prefix>
# Each line of the plan is: <seconds to wait> <key NAME | down NAME | up NAME | move X,Y | click X,Y | shot NAME>
T=/home/dev/.t3/worktrees/snowfear/tools; mkdir -p "$3"
timeout 120 docker run --rm --init --network none --memory 2g --cpus 3 \
  -v "$(realpath "$1")":/game:ro -v $T/inside.sh:/inside.sh:ro -v "$(realpath "$2")":/plan:ro -v "$(realpath "$3")":/shots \
  snowfear-headless bash /inside.sh "$4"
