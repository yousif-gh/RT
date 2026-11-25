use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// Pinhole camera placed at `from`, looking at `look_at`.
pub struct Camera {
    origin: Point3,
    lower_left: Point3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    /// `vfov_deg`: vertical field of view in degrees. `aspect`: width / height.
    pub fn new(from: Point3, look_at: Point3, vfov_deg: f64, aspect: f64) -> Self {
        let vup = Vec3::new(0.0, 1.0, 0.0);
        let h = (vfov_deg.to_radians() / 2.0).tan();
        let view_h = 2.0 * h;
        let view_w = aspect * view_h;

        // Orthonormal camera basis: w points backward, u right, v up.
        let w = (from - look_at).normalize();
        let u = vup.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = view_w * u;
        let vertical = view_h * v;
        Self {
            origin: from,
            lower_left: from - horizontal / 2.0 - vertical / 2.0 - w,
            horizontal,
            vertical,
        }
    }

    /// Ray through the viewport at (s, t), both in [0, 1]; (0, 0) is bottom-left.
    pub fn ray(&self, s: f64, t: f64) -> Ray {
        let target = self.lower_left + s * self.horizontal + t * self.vertical;
        Ray::new(self.origin, (target - self.origin).normalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_ray_points_at_target() {
        let from = Vec3::new(1.0, 2.0, 3.0);
        let at = Vec3::new(-2.0, 0.0, -1.0);
        let cam = Camera::new(from, at, 60.0, 4.0 / 3.0);
        let d = cam.ray(0.5, 0.5).dir;
        assert!((d - (at - from).normalize()).length() < 1e-9);
    }
}
