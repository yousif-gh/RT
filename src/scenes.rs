//! The 4 required scenes. Each returns a camera + scene for the given aspect ratio.

use crate::camera::Camera;
use crate::render::{Light, Scene};
use crate::shapes::{Cube, Cylinder, Hittable, Plane, Sphere};
use crate::vec3::{Color, Point3, Vec3};

const BACKGROUND: Color = Color::new(0.05, 0.05, 0.1);

fn floor() -> Box<dyn Hittable> {
    Box::new(Plane { point: Point3::new(0.0, -1.0, 0.0), normal: Vec3::new(0.0, 1.0, 0.0), color: Color::new(0.8, 0.8, 0.8) })
}

/// Builds scene `n` (1-4), or `None` if `n` is out of range.
pub fn build(n: u8, aspect: f64) -> Option<(Camera, Scene)> {
    match n {
        1 => Some(sphere(aspect)),
        2 => Some(plane_and_cube(aspect)),
        3 => Some(all_objects(Point3::new(0.0, 2.0, 8.0), aspect)),
        4 => Some(all_objects(Point3::new(-7.0, 4.0, 4.0), aspect)),
        _ => None,
    }
}

/// Scene 1: one sphere, full brightness.
fn sphere(aspect: f64) -> (Camera, Scene) {
    let cam = Camera::new(Point3::new(0.0, 1.0, 6.0), Point3::new(0.0, 0.0, 0.0), 40.0, aspect);
    let scene = Scene {
        objects: vec![
            floor(),
            Box::new(Sphere { center: Point3::new(0.0, 0.0, 0.0), radius: 1.0, color: Color::new(0.9, 0.1, 0.1) }),
        ],
        lights: vec![Light { position: Point3::new(5.0, 6.0, 4.0), brightness: 1.0 }],
        ambient: 0.1,
        background: BACKGROUND,
    };
    (cam, scene)
}

/// Scene 2: plane + cube, dimmer light than scene 1.
fn plane_and_cube(aspect: f64) -> (Camera, Scene) {
    let cam = Camera::new(Point3::new(3.0, 3.0, 6.0), Point3::new(0.0, 0.0, 0.0), 40.0, aspect);
    let scene = Scene {
        objects: vec![
            floor(),
            Box::new(Cube { center: Point3::new(0.0, 0.0, 0.0), size: 2.0, color: Color::new(0.1, 0.6, 0.9) }),
        ],
        lights: vec![Light { position: Point3::new(5.0, 6.0, 4.0), brightness: 0.45 }],
        ambient: 0.05,
        background: BACKGROUND,
    };
    (cam, scene)
}

/// Scenes 3 & 4: one of each object; only the camera position differs.
fn all_objects(cam_pos: Point3, aspect: f64) -> (Camera, Scene) {
    let cam = Camera::new(cam_pos, Point3::new(0.0, 0.0, 0.0), 40.0, aspect);
    let scene = Scene {
        objects: vec![
            floor(),
            Box::new(Sphere { center: Point3::new(-2.2, 0.0, 0.0), radius: 1.0, color: Color::new(0.9, 0.1, 0.1) }),
            Box::new(Cube { center: Point3::new(0.0, 0.0, 0.0), size: 2.0, color: Color::new(0.1, 0.6, 0.9) }),
            Box::new(Cylinder { center: Point3::new(2.2, 0.0, 0.0), radius: 0.8, height: 2.0, color: Color::new(0.2, 0.8, 0.2) }),
        ],
        lights: vec![Light { position: Point3::new(5.0, 6.0, 4.0), brightness: 1.0 }],
        ambient: 0.1,
        background: BACKGROUND,
    };
    (cam, scene)
}
