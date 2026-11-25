# Project Brief — rt (Rust ray tracer)

**Goal:** CLI ray tracer writing P3 PPM to stdout (`cargo run --release > out.ppm`).

## Functional requirements
- Objects: sphere, cube, plane, cylinder; position configurable before render.
- Movable camera (position + look-at).
- Light: adjustable brightness, hard shadows.
- Resolution easily changed (CLI flag).
- 4 deliverable images at 800x600:
  1. sphere
  2. plane + cube, lower brightness than #1
  3. all four objects
  4. same as #3, different camera
- Markdown docs: features, how to create each object, change brightness, move camera.

## Non-functional
- Fast enough for auditors: release build, parallel rows.
- Usable by a stranger after reading docs.

## Out of scope (bonus, later behind flags)
Reflection/refraction (`-r`), textures, particles, fluids.

## Decisions
- Rust, std only except `rayon` (added at M4, ask first).
- Scenes defined in Rust code, picked by CLI arg. No scene-file parser.
