# rt — a small ray tracer in Rust

`rt` renders 3D scenes made of spheres, cubes, cylinders and planes into `.ppm` images. Each pixel is computed by shooting a ray from a camera into the scene, finding the nearest object it hits, and lighting that point from every light source that is not blocked (which produces shadows).

| Scene 1 | Scene 2 | Scene 3 | Scene 4 |
| --- | --- | --- | --- |
| ![scene 1](images/scene1.png) | ![scene 2](images/scene2.png) | ![scene 3](images/scene3.png) | ![scene 4](images/scene4.png) |

## Features

- **4 object types:** sphere, cube, cylinder, flat plane. Each can be placed anywhere and given any color.
- **Movable camera:** set where the camera is, what point it looks at, and its field of view.
- **Lighting:** any number of point lights, each with its own brightness, plus an ambient level so shadows are never fully black.
- **Shadows:** a point is lit by a light only if nothing sits between them.
- **Any resolution:** set width and height on the command line.
- **Fast:** image rows are rendered in parallel on all CPU cores. An 800x600 image takes well under a second in a release build.
- **Output:** plain-text PPM (`P3`) written to standard output.

## Quick start

Requires Rust (cargo) 1.85 or newer.

```sh
# Render scene 1 at the default 800x600
cargo run --release > scene1.ppm

# Render scene 3 at a small test size
cargo run --release -- --scene 3 --width 200 --height 150 > test.ppm

# Show help
cargo run --release -- --help
```

Always use `--release`; a debug build is many times slower.
The `--` separates cargo's own flags from `rt`'s flags.

### Command-line flags

| Flag | Meaning | Default |
| --- | --- | --- |
| `--scene N` | Which scene to render (1-4, see below) | `1` |
| `--width W` | Image width in pixels | `800` |
| `--height H` | Image height in pixels | `600` |
| `--help` | Print usage and exit | |

Invalid input (unknown flag, scene outside 1-4, zero or non-numeric size) prints an error and the usage text, and exits with code 2.

### Built-in scenes

| # | Content |
| --- | --- |
| 1 | A sphere on a plane |
| 2 | A plane and a cube, lit with a dimmer light than scene 1 |
| 3 | One sphere, one cube, one cylinder and a plane |
| 4 | Scene 3 seen from a different camera position |

Pre-rendered 800x600 versions are in `images/scene1.ppm` … `images/scene4.ppm`.

### Viewing PPM files

Most image viewers open `.ppm` directly (GIMP, `eog`, `feh`, macOS Preview). With ImageMagick you can convert to PNG: `convert scene1.ppm scene1.png`.

## How it works

1. **Camera** (`src/camera.rs`) turns each pixel into a ray starting at the camera position.
2. **Shapes** (`src/shapes.rs`) each answer one question: "does this ray hit me, and where?" The nearest hit across all objects wins.
3. **Lighting** (`src/render.rs`) colors the hit point:
   `color = object color × (ambient + Σ brightness × cos(angle to light))`
   for every light whose path is not blocked. The angle term makes surfaces facing the light brighter. Blocked lights give shadows.
4. **Output** (`src/render.rs`) writes the PPM header and one `r g b` line per pixel, top-left to bottom-right.

Coordinates: `y` points up. In the built-in scenes the floor is the plane `y = -1`, and objects sit around the origin.

## Making your own scene

Scenes are written in Rust in `src/scenes.rs`. The easiest way to start is to edit one of the existing scene functions, or add a new one and a new number in `build`:

```rust
pub fn build(n: u8, aspect: f64) -> Option<(Camera, Scene)> {
    match n {
        1 => Some(sphere(aspect)),
        // ...
        5 => Some(my_scene(aspect)),
        _ => None,
    }
}
```

If you add a scene number, also update the `1..=4` check and the help text in `src/main.rs`.

A scene function returns a camera and a scene:

```rust
fn my_scene(aspect: f64) -> (Camera, Scene) {
    let cam = Camera::new(Point3::new(0.0, 2.0, 8.0), Point3::new(0.0, 0.0, 0.0), 40.0, aspect);
    let scene = Scene {
        objects: vec![
            floor(),
            Box::new(Sphere { center: Point3::new(0.0, 0.0, 0.0), radius: 1.0, color: Color::new(0.9, 0.1, 0.1) }),
        ],
        lights: vec![Light { position: Point3::new(5.0, 6.0, 4.0), brightness: 1.0 }],
        ambient: 0.1,
        background: Color::new(0.05, 0.05, 0.1),
    };
    (cam, scene)
}
```

Colors use values from `0.0` to `1.0` for red, green and blue: `Color::new(0.9, 0.1, 0.1)` is red.

### Creating objects

Every object goes inside `objects: vec![ ... ]`, wrapped in `Box::new(...)`. Change an object's position by changing its `center` (or `point` for a plane).

**Sphere**: center point and radius.

```rust
Box::new(Sphere {
    center: Point3::new(1.0, 1.0, 1.0),
    radius: 1.0,
    color: Color::new(0.9, 0.1, 0.1),
})
```

**Cube**: center point and edge length. Cubes are aligned with the x, y and z axes.

```rust
Box::new(Cube {
    center: Point3::new(0.0, 0.0, 0.0),
    size: 2.0,
    color: Color::new(0.1, 0.6, 0.9),
})
```

**Cylinder**: center point (middle of the cylinder), radius and height. Cylinders stand upright along the y-axis and have flat caps.

```rust
Box::new(Cylinder {
    center: Point3::new(2.2, 0.0, 0.0),
    radius: 0.8,
    height: 2.0,
    color: Color::new(0.2, 0.8, 0.2),
})
```

**Plane**: any point on the plane and the direction it faces (its normal). This one is a horizontal floor at `y = -1`:

```rust
Box::new(Plane {
    point: Point3::new(0.0, -1.0, 0.0),
    normal: Vec3::new(0.0, 1.0, 0.0),
    color: Color::new(0.8, 0.8, 0.8),
})
```

To make an object sit on the floor at `y = -1`, set its center `y` to `-1 + radius` (sphere), `-1 + size / 2` (cube) or `-1 + height / 2` (cylinder).

### Changing brightness

Brightness is controlled in two places in `Scene`:

- **`Light { brightness }`**: how strong each light is. `1.0` is full strength, `0.5` is half. Lower values give a darker image; this is how scene 2 is darker than scene 1 (`0.45` instead of `1.0`).
- **`ambient`**: light every surface gets, even in shadow. `0.0` makes shadows pure black; `0.1` is a good default.

```rust
lights: vec![Light { position: Point3::new(5.0, 6.0, 4.0), brightness: 0.45 }],
ambient: 0.05,
```

Move a light by changing its `position`; shadows fall on the side away from it. Add more lights by adding more `Light { ... }` entries. If the total gets above `1.0`, bright areas will saturate to pure color.

### Changing the camera

```rust
Camera::new(from, look_at, vfov_degrees, aspect)
```

- `from`: where the camera is.
- `look_at`: the point the camera aims at (it is placed at the image center).
- `vfov_degrees`: vertical field of view. Smaller zooms in, larger zooms out; `40.0` is a good default.
- `aspect`: pass the `aspect` argument through unchanged; it comes from `--width` / `--height` so images are never stretched.

Scenes 3 and 4 use the same objects; only `from` changes:

```rust
3 => Some(all_objects(Point3::new(0.0, 2.0, 8.0), aspect)),   // front view
4 => Some(all_objects(Point3::new(-7.0, 4.0, 4.0), aspect)),  // from the left and above
```

The camera's "up" is always the y-axis, so do not place it directly above or below `look_at` (looking straight up or down).

After editing, rebuild and render:

```sh
cargo run --release -- --scene 5 > my_scene.ppm
```

## Project layout

| File | Purpose |
| --- | --- |
| `src/main.rs` | Command-line flags, picks the scene, starts rendering |
| `src/scenes.rs` | The 4 built-in scenes; add your own here |
| `src/shapes.rs` | `Sphere`, `Cube`, `Cylinder`, `Plane` and the ray-hit math |
| `src/render.rs` | `Scene`, `Light`, lighting, shadows, parallel rendering, PPM output |
| `src/camera.rs` | `Camera`: turns pixels into rays |
| `src/vec3.rs` | 3D vector math (`Vec3`, `Point3`, `Color`) |
| `src/ray.rs` | `Ray`: a start point and a direction |

## Tests

```sh
cargo test
```

Covers vector math, camera aiming, ray hits and misses for every shape, lit vs. shadowed points, and command-line parsing.
