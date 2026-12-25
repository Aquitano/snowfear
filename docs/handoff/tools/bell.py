"""Makes assets/sound/bell_1.flac, which is calculated and uses no recording.

    mise x uv@latest -- uv run --with numpy --with soundfile docs/handoff/tools/bell.py assets/sound/bell_1.flac
"""

import sys

import numpy as np
import soundfile

RATE=32000
t=np.arange(int(3.6*RATE))/RATE
base=262.0
wave=np.zeros_like(t)
# Hum, prime, minor third, fifth, nominal and above, each a little split so that it beats.
for ratio,gain,decay,split in [(0.5,.55,1.7,.4),(1.0,.8,1.1,.9),(1.19,.7,.9,1.3),(1.5,.35,.6,1.1),(2.0,.8,.7,1.9),(2.66,.4,.35,2.3),(3.01,.35,.28,2.0),(4.1,.25,.16,3.0),(5.4,.2,.09,4.0),(6.8,.14,.06,4.0)]:
    f=base*ratio
    wave+=gain*np.exp(-t/decay)*(np.sin(2*np.pi*f*t)+.7*np.sin(2*np.pi*(f+split)*t+.6))
rng=np.random.default_rng(7)
clap=rng.uniform(-1,1,len(t))*np.exp(-t/.012)
wave=wave*np.minimum(t/.0015,1)+1.6*clap
# The crack in it rattles for a moment.
wave+=.5*np.sign(np.sin(2*np.pi*131*t))*np.exp(-t/.05)*rng.uniform(.3,1,len(t))
wave*=np.minimum(1,(t[-1]-t)/.4)
soundfile.write(sys.argv[1],wave/np.abs(wave).max()*.9,RATE,subtype='PCM_16')
