use crate::camera::Camera;
use crate::ray::Ray;
use crate::shapes::{Hittable, closest_hit};
use crate::vec3::{Color, Point3};
use rayon::prelude::*;
use std::io::{self, Write};

/// White point light. `brightness` scales its contribution (1.0 = full).
pub struct Light {
    pub position: Point3,
    pub brightness: f64,
}

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<Light>,
    /// Light every surface gets even in shadow (0.0..1.0).
    pub ambient: f64,
    pub background: Color,
}

/// Small offset so shadow rays don't re-hit the surface they start on ("shadow acne").
const EPS: f64 = 1e-4;

impl Scene {
    /// Color seen along `ray`: ambient + diffuse (Lambert) from every light not blocked.
    pub fn shade(&self, ray: &Ray) -> Color {
        let Some(hit) = closest_hit(&self.objects, ray, EPS, f64::INFINITY) else {
            return self.background;
        };
        let mut intensity = self.ambient;
        for light in &self.lights {
            let to_light = light.position - hit.point;
            let dist = to_light.length();
            let dir = to_light / dist;
            let facing = hit.normal.dot(dir);
            if facing <= 0.0 {
                continue; // light is behind the surface
            }
            let shadow_ray = Ray::new(hit.point + EPS * hit.normal, dir);
            if closest_hit(&self.objects, &shadow_ray, EPS, dist).is_some() {
                continue; // something blocks the light
            }
            intensity += light.brightness * facing;
        }
        hit.color * intensity
    }

    /// Renders to `out` as P3 PPM, row 0 = top of the image.
    /// Rows are traced in parallel on all CPU cores, then written in order.
    pub fn render(&self, cam: &Camera, width: usize, height: usize, out: &mut impl Write) -> io::Result<()> {
        let rows: Vec<Vec<Color>> = (0..height)
            .into_par_iter()
            .map(|j| {
                let t = 1.0 - (j as f64 + 0.5) / height as f64;
                (0..width)
                    .map(|i| self.shade(&cam.ray((i as f64 + 0.5) / width as f64, t)))
                    .collect()
            })
            .collect();

        writeln!(out, "P3\n{width} {height}\n255")?;
        for c in rows.into_iter().flatten() {
            write_color(out, c)?;
        }
        out.flush()
    }
}

/// Writes one pixel as "r g b". Components are clamped to [0, 1].
fn write_color(out: &mut impl Write, c: Color) -> io::Result<()> {
    let to_byte = |v: f64| (255.999 * v.clamp(0.0, 1.0)) as u8;
    writeln!(out, "{} {} {}", to_byte(c.x), to_byte(c.y), to_byte(c.z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::Sphere;
    use crate::vec3::Vec3;

    fn sphere(y: f64, r: f64) -> Box<dyn Hittable> {
        Box::new(Sphere { center: Vec3::new(0.0, y, 0.0), radius: r, color: Color::new(1.0, 1.0, 1.0) })
    }

    // Ray straight down onto top of unit sphere; light directly above.
    fn top_brightness(objects: Vec<Box<dyn Hittable>>) -> f64 {
        let scene = Scene {
            objects,
            lights: vec![Light { position: Vec3::new(0.0, 10.0, 0.0), brightness: 0.8 }],
            ambient: 0.1,
            background: Color::default(),
        };
        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        scene.shade(&ray).x
    }

    #[test]
    fn lit_point_gets_ambient_plus_light() {
        assert!((top_brightness(vec![sphere(0.0, 1.0)]) - 0.9).abs() < 1e-9);
    }

    #[test]
    fn blocked_point_gets_only_ambient() {
        // Small sphere at y=5 sits between the surface and the light.
        let b = top_brightness(vec![sphere(0.0, 1.0), sphere(5.0, 0.5)]);
        assert!((b - 0.1).abs() < 1e-9);
    }
}
