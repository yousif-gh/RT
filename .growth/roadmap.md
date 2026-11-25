# Roadmap

| # | Milestone | Acceptance | Product | Learning |
| --- | --- | --- | --- | --- |
| M0 | Foundation: Vec3, Ray, PPM writer | `cargo run > grad.ppm` opens as 200x100 gradient; Vec3 unit tests pass | Verified | Executor (AI-generated) |
| M1 | Camera + sphere | Red sphere centered, correct aspect | Verified | Executor (AI-generated) |
| M2 | Lighting + shadows | Diffuse shading, brightness param, shadow visible | Verified | Executor (AI-generated) |
| M3 | Plane, cube, cylinder | Each renders correctly, shadows on plane | Verified | Executor (AI-generated) |
| M4 | CLI + 4 scenes + rayon | `--scene N --width W --height H`; 4 PPMs at 800x600 | Verified | Executor (AI-generated) |
| M5 | Docs | Stranger can add object/change light/camera from doc alone | Verified | Executor (AI-generated) |
| M6 | Bonus: reflection `-r` | Mirror sphere | Not started | Executor |

**Mode: Executor for all milestones (user choice, 2026-11-24).**

## M0 — Foundation (Verified)

**Brief:** Math core and image output. `cargo run --release > grad.ppm` writes a 200x100 color gradient as P3 PPM, proving the output pipeline works before any 3D code. 4 unit tests pass, clippy clean.

| File | What it does |
| --- | --- |
| `src/vec3.rs` | `Vec3` struct (`x, y, z: f64`) with `+ - * / neg`, `dot`, `cross`, `length`, `normalize`. Aliases `Point3`, `Color`. 3 unit tests. |
| `src/ray.rs` | `Ray { origin, dir }` and `at(t)` = point at distance `t` along ray. 1 unit test. |
| `src/main.rs` | Writes PPM header (`P3`, size, `255`) and one `r g b` line per pixel via buffered stdout; `write_color` clamps 0..1 → 0..255. |
| `Cargo.toml` | Package `rt`, edition 2024, no dependencies (rayon added in M4). |

## M1 — Camera + sphere (Verified)

**Brief:** First 3D render. Camera shoots one ray per pixel center; rays hitting the sphere return its flat color, misses return a white-to-blue sky gradient. `cargo run --release > m1.ppm` gives a 400x300 image with a round red sphere centered (verified visually). 8 unit tests pass, clippy clean. No lighting yet — sphere is flat red until M2.

| File | What it does |
| --- | --- |
| `src/camera.rs` | `Camera::new(from, look_at, vfov_deg, aspect)` builds camera basis (right/up/back) and viewport; `ray(s, t)` returns unit-direction ray through viewport point, `(0,0)` = bottom-left. 1 test (center ray hits target). |
| `src/shapes.rs` | `Hit` (t, point, normal facing the ray, color); `Hittable` trait (`hit(ray, t_min, t_max)`) that every shape implements; `Sphere` via quadratic solve; `closest_hit` picks nearest hit across objects. 3 tests. |
| `src/main.rs` | Now builds camera + object list, `ray_color` (object color or sky), loops pixels top→bottom writing PPM. Size 400x300 hardcoded (CLI in M4). |

## M2 — Lighting + shadows (Verified)

**Brief:** Real shading. Each hit gets ambient light plus diffuse (Lambert: brightness × cos of angle between surface normal and light direction) from every point light; a shadow ray toward each light skips it if anything blocks the path. `cargo run --release > m2.ppm` shows a shaded red sphere casting a shadow on a gray ground (verified visually). 10 unit tests pass, clippy clean. Ground is a huge sphere until Plane arrives in M3.

| File | What it does |
| --- | --- |
| `src/render.rs` | New. `Light { position, brightness }`; `Scene { objects, lights, ambient, background }`; `shade(ray)` = ambient + unblocked Lambert light (shadow rays offset by `EPS` to avoid acne); `render(cam, w, h, out)` writes the PPM; `write_color` moved here. 2 tests (lit vs shadowed point). |
| `src/main.rs` | Now only builds camera + `Scene` (sphere, ground, 1 light) and calls `scene.render`. `#![allow(dead_code)]` removed. |
| `src/vec3.rs` | Removed unused `hadamard` (white lights only; add back if colored lights needed). |

## M3 — Plane, cube, cylinder (Verified)

**Brief:** All 4 required shapes. Each implements `Hittable`, so lighting and shadows work for them with no render changes. `cargo run --release > m3.ppm` shows sphere, cube, cylinder on a real flat plane with shadows (verified visually; cylinder shading checked by pixel values — brightest on the side facing the light). 13 unit tests pass, clippy clean. Cube is axis-aligned and cylinder is upright (y-axis); rotation not required by spec.

| File | What it does |
| --- | --- |
| `src/shapes.rs` | Added `Plane { point, normal, color }` (ray–plane formula, parallel rays miss); `Cube { center, size, color }` (slab method, face normal from the dominant axis); `Cylinder { center, radius, height, color }` (side quadratic in x/z limited by height + two cap discs, nearest wins). 3 new tests: plane hit/parallel, cube front/top/inside/miss, cylinder side/cap/above-miss. |
| `src/main.rs` | Demo scene: plane floor + sphere, cube, cylinder in a row, 1 light. Huge-sphere ground removed. |

## M4 — CLI + 4 scenes + rayon (Verified)

**Brief:** Auditor-ready. `rt --scene N --width W --height H > out.ppm` picks one of 4 required scenes at any resolution (default 800x600); bad input prints an error + usage and exits 2. Rows render in parallel on all cores: each 800x600 scene takes ~0.07s (release build). The 4 deliverable images are in `images/` and were checked visually: scene 2 is visibly dimmer than scene 1, scene 4 is scene 3 from another angle. 15 unit tests pass, clippy clean.

| File | What it does |
| --- | --- |
| `src/scenes.rs` | New. `build(n, aspect)` returns camera + scene for 1 sphere / 2 plane+cube at brightness 0.45 (vs 1.0) / 3 all four objects / 4 same objects, camera at `(-7, 4, 4)`. Shared `floor()` and background. |
| `src/main.rs` | Now CLI only: `parse_args` handles `--scene`, `--width`, `--height`, `--help` with validation; prints usage on error (exit 2); calls `scenes::build` + `render`. 2 tests (valid flags, bad input). |
| `src/render.rs` | `render` traces rows in parallel with rayon (`into_par_iter`), then writes pixels in order. |
| `Cargo.toml` | Added `rayon = "1.12.0"`. |
| `images/scene1-4.ppm` | The 4 required 800x600 deliverables. |

## M5 — Documentation (Verified)

**Brief:** User guide in `README.md` covering every spec requirement: features, how to run (flags, scenes, viewing PPMs), how it works, and code examples to create each of the 4 objects, change brightness (light `brightness` + `ambient`), and move the camera (`from`, `look_at`, field of view). The "make your own scene" example was compile-checked by temporarily adding it as scene 5 (passed, then reverted). 15 tests still pass.

| File | What it does |
| --- | --- |
| `README.md` | New. User guide: features, quick start, flags table, built-in scenes, how it works, own-scene tutorial with code for sphere/cube/cylinder/plane, brightness, camera, project layout, tests. |
| `images/scene1-4.png` | 400x300 PNG previews of the 4 scenes, shown at the top of the README (markdown viewers can't show PPM). |
