# Agent guide

## Visual feedback loop

The client can render itself into inspectable images and animations, so visual
changes (fire simulation, textures, layout, HUD states, motion) can be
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
   on the firebox opening, best for judging flame shape and motion.
2. `captures/<scenario>/contact-sheet.png` — a grid of full-screen frames.
3. `captures/<scenario>/frames/frame-000.png` … — exact full-resolution frames.
4. `captures/<scenario>/furnace/frame-000.png` … — full-resolution firebox
   crops.
5. `captures/<scenario>/textures/fire-contact-sheet.png` and
   `fire-000.png` … — the raw simulation temperature frames on a firebox-dark
   background with alpha preserved.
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

| Variable                             | Default | Meaning                                          |
| ------------------------------------ | ------- | ------------------------------------------------ |
| `CLEVELAND_STEAMER_CAPTURE`          | unset   | output directory; enables capture mode           |
| `CLEVELAND_STEAMER_CAPTURE_SCENARIO` | `even`  | `cold`, `kindling`, `building`, `even`, `choked` |
| `CLEVELAND_STEAMER_CAPTURE_FRAMES`   | `24`    | number of screenshots to take                    |
| `CLEVELAND_STEAMER_CAPTURE_FPS`      | `12`    | animation frame rate                             |
| `CLEVELAND_STEAMER_CAPTURE_SETTLE`   | `0.8`   | seconds to warm up before the first frame        |
| `CLEVELAND_STEAMER_CAPTURE_SHOVEL`   | `1`     | set to `0` to skip the scripted shovel pulse     |

Capture mode needs a graphical session (`DISPLAY` or `WAYLAND_DISPLAY`), which
the development environment provides. It sets `WinitSettings::continuous()` so
the scene keeps ticking even when the capture window is unfocused.

### GPU fire backend

The fire simulation runs as WGSL compute in
`crates/cleveland-steamer/assets/fire_gpu.wgsl`, driven by the render-world
plugin in `src/fire_gpu.rs`. The CPU solver in `src/fire.rs` is kept as the
tested reference implementation; the game itself only runs the compute path.
Capture mode mirrors the GPU texture back to the CPU through Bevy's GPU readback
so the `textures/` exports keep working.

```sh
# headless GPU correctness + timing benchmark (needs a GPU adapter)
cargo test -p cleveland-steamer -- --ignored --nocapture
```

### Adding new visual output

- New simulation images: export snapshots from `FireSimulation` in
  `crates/cleveland-steamer/src/ui/resources.rs`, or add exporters in
  `crates/cleveland-steamer/src/capture.rs`.
- New camera/page states: add a variant to `CaptureScenario` in
  `crates/cleveland-steamer/src/capture.rs` so it can be captured
  deterministically.
- The capture code lives in `crates/cleveland-steamer/src/capture.rs`;
  the script lives in `scripts/capture.sh`.
