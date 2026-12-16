# Agent guide

## Visual feedback loop

The client can render itself into inspectable images and animations, so visual
changes (procedural textures, flames, layout, HUD states, motion) can be
verified instead of guessed. Capture runs offline, ignore the player's save
file, and exit on their own.

### Quick start

```sh
./scripts/capture.sh even          # writes captures/even/
./scripts/capture.sh kindling      # other scenes: cold, building, choked
```

Then inspect the outputs with Zed's `read_file` tool (it renders PNG and GIF
images):

1. `captures/<scenario>/firebox-contact-sheet.png` — a grid of frames zoomed
   on the firebox, best for judging flame shape and motion.
2. `captures/<scenario>/contact-sheet.png` — a grid of full-screen frames.
3. `captures/<scenario>/frames/frame-000.png` … — exact full-resolution frames.
4. `captures/<scenario>/furnace/frame-000.png` … — full-resolution firebox crops.
5. `captures/<scenario>/textures/flame-contact-sheet.png` and
   `flame-0.png` … `flame-3.png` — the raw procedural flame textures on a
   firebox-dark background and with alpha preserved.
6. `captures/<scenario>/animation.gif` and `firebox.gif` — looping animations
   for a human viewer.

After changing visuals, re-run the script and read the generated images again.
Iterate until the frames look right.

### Running capture directly

`scripts/capture.sh` only sets environment variables and runs the client:

```sh
CLEVELAND_STEAMER_CAPTURE=captures/even \
CLEVELAND_STEAMER_CAPTURE_SCENARIO=even \
CLEVELAND_STEAMER_OFFLINE=1 \
cargo run -p cleveland-steamer
```

| Variable                          | Default | Meaning                                      |
| --------------------------------- | ------- | -------------------------------------------- |
| `CLEVELAND_STEAMER_CAPTURE`       | unset   | output directory; enables capture mode       |
| `CLEVELAND_STEAMER_CAPTURE_SCENARIO` | `even` | `cold`, `kindling`, `building`, `even`, `choked` |
| `CLEVELAND_STEAMER_CAPTURE_FRAMES`  | `24`    | number of screenshots to take                |
| `CLEVELAND_STEAMER_CAPTURE_FPS`     | `12`    | animation frame rate                         |
| `CLEVELAND_STEAMER_CAPTURE_SETTLE`  | `0.8`   | seconds to warm up before the first frame    |
| `CLEVELAND_STEAMER_CAPTURE_SHOVEL`  | `1`     | set to `0` to skip the scripted shovel pulse |

Capture mode needs a graphical session (`DISPLAY` or `WAYLAND_DISPLAY`), which
the development environment provides. It sets `WinitSettings::continuous()` so
the scene keeps ticking even when the capture window is unfocused.

### Adding new visual output

- New procedural images: register their handles if they should be exported
  alongside `FlameTextures` in `client/src/ui/resources.rs`, or export them in
  `client/src/capture.rs`.
- New camera/page states: add a variant to `CaptureScenario` in
  `client/src/capture.rs` so it can be captured deterministically.
- The capture code lives in `client/src/capture.rs`; the script lives in
  `scripts/capture.sh`.
