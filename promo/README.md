# Bloop promo video (HyperFrames)

Source of the 9:16 Instagram Reels promo (1080x1920, 60 fps, 8 bars = 20.15 s).

- `index.html` – the composition (v11, built from `build/body11.html` by `build/gen11.py`)
- `assets/ui/` – UI slices used by the composition
- `build/` – template, generator and SFX timing data

Not included: the music track and sound-effect WAVs (the song is copyrighted).
Put your own `assets/music.wav` and `assets/sfx/*.wav` in place, or run `build/gen11.py`
without music for a silent cut, then render with:

```
hyperframes render --fps 60 -q delivery --video-bitrate 16M --max-bitrate 20M --keyframe-interval 1
```
