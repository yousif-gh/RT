use crate::ray::Ray;
use crate::vec3::{Color, Point3, Vec3};

/// Info about where a ray struck a surface.
pub struct Hit {
    pub t: f64,
    pub point: Point3,
    /// Unit normal, always facing against the incoming ray.
    pub normal: Vec3,
    pub color: Color,
}

impl Hit {
    /// Builds a hit, flipping `outward_normal` so it faces the ray.
    pub fn new(ray: &Ray, t: f64, outward_normal: Vec3, color: Color) -> Self {
        let normal = if ray.dir.dot(outward_normal) < 0.0 {
            outward_normal
        } else {
            -outward_normal
        };
        Self { t, point: ray.at(t), normal, color }
    }
}

/// Anything a ray can hit. Return the hit only if `t_min < t < t_max`.
pub trait Hittable: Sync {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit>;
}

pub struct Sphere {
    pub center: Point3,
    pub radius: f64,
    pub color: Color,
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        // Solve |origin + t*dir - center|^2 = r^2 for t (quadratic, half-b form).
        let oc = ray.origin - self.center;
        let a = ray.dir.dot(ray.dir);
        let half_b = oc.dot(ray.dir);
        let c = oc.dot(oc) - self.radius * self.radius;
        let disc = half_b * half_b - a * c;
        if disc < 0.0 {
            return None;
        }
        let sqrt_d = disc.sqrt();
        // Nearest root first; fall back to far root (ray starting inside sphere).
        let t = [(-half_b - sqrt_d) / a, (-half_b + sqrt_d) / a]
            .into_iter()
            .find(|&t| t > t_min && t < t_max)?;
        let outward = (ray.at(t) - self.center) / self.radius;
        Some(Hit::new(ray, t, outward, self.color))
    }
}

/// Infinite flat plane through `point`, facing `normal`.
pub struct Plane {
    pub point: Point3,
    pub normal: Vec3,
    pub color: Color,
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let n = self.normal.normalize();
        let denom = n.dot(ray.dir);
        if denom.abs() < 1e-9 {
            return None; // ray parallel to plane
        }
        let t = (self.point - ray.origin).dot(n) / denom;
        (t > t_min && t < t_max).then(|| Hit::new(ray, t, n, self.color))
    }
}

/// Axis-aligned cube centered at `center` with edge length `size`.
pub struct Cube {
    pub center: Point3,
    pub size: f64,
    pub color: Color,
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        // Slab method: intersect the ray's t-ranges inside each pair of parallel faces.
        let half = self.size / 2.0;
        let (o, d, c) = (ray.origin, ray.dir, self.center);
        let mut near = f64::NEG_INFINITY;
        let mut far = f64::INFINITY;
        for (o, d, c) in [(o.x, d.x, c.x), (o.y, d.y, c.y), (o.z, d.z, c.z)] {
            let t1 = (c - half - o) / d;
            let t2 = (c + half - o) / d;
            near = near.max(t1.min(t2));
            far = far.min(t1.max(t2));
        }
        if near > far {
            return None;
        }
        // Entering face first; far face if ray starts inside.
        let t = [near, far].into_iter().find(|&t| t > t_min && t < t_max)?;
        // Normal = axis where the hit point sits furthest from center (that face).
        let p = (ray.at(t) - c) / half;
        let (ax, ay, az) = (p.x.abs(), p.y.abs(), p.z.abs());
        let normal = if ax >= ay && ax >= az {
            Vec3::new(p.x.signum(), 0.0, 0.0)
        } else if ay >= az {
            Vec3::new(0.0, p.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, p.z.signum())
        };
        Some(Hit::new(ray, t, normal, self.color))
    }
}

/// Upright (y-axis) capped cylinder; `center` is the middle of its axis.
pub struct Cylinder {
    pub center: Point3,
    pub radius: f64,
    pub height: f64,
    pub color: Color,
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let oc = ray.origin - self.center;
        let d = ray.dir;
        let half_h = self.height / 2.0;
        let r2 = self.radius * self.radius;
        let in_range = |t: f64| t > t_min && t < t_max;
        let mut best: Option<(f64, Vec3)> = None;
        let mut consider = |t: f64, n: Vec3| {
            if in_range(t) && best.is_none_or(|(bt, _)| t < bt) {
                best = Some((t, n));
            }
        };

        // Side: circle x^2 + z^2 = r^2 (quadratic in t), limited to |y| <= half_h.
        let a = d.x * d.x + d.z * d.z;
        if a > 1e-12 {
            let half_b = oc.x * d.x + oc.z * d.z;
            let c = oc.x * oc.x + oc.z * oc.z - r2;
            let disc = half_b * half_b - a * c;
            if disc >= 0.0 {
                let sq = disc.sqrt();
                for t in [(-half_b - sq) / a, (-half_b + sq) / a] {
                    let y = oc.y + t * d.y;
                    if y.abs() <= half_h {
                        let p = oc + t * d;
                        consider(t, Vec3::new(p.x, 0.0, p.z) / self.radius);
                    }
                }
            }
        }

        // Caps: planes y = ±half_h, inside the circle.
        if d.y.abs() > 1e-12 {
            for (y, n) in [(half_h, 1.0), (-half_h, -1.0)] {
                let t = (y - oc.y) / d.y;
                let p = oc + t * d;
                if p.x * p.x + p.z * p.z <= r2 {
                    consider(t, Vec3::new(0.0, n, 0.0));
                }
            }
        }

        best.map(|(t, n)| Hit::new(ray, t, n, self.color))
    }
}

/// Closest hit among all objects.
pub fn closest_hit(objects: &[Box<dyn Hittable>], ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    for obj in objects {
        let limit = best.as_ref().map_or(t_max, |h| h.t);
        if let Some(h) = obj.hit(ray, t_min, limit) {
            best = Some(h);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_sphere_at(z: f64) -> Sphere {
        Sphere { center: Vec3::new(0.0, 0.0, z), radius: 1.0, color: Color::new(1.0, 0.0, 0.0) }
    }

    #[test]
    fn sphere_hit_front_face() {
        let s = unit_sphere_at(-5.0);
        let r = Ray::new(Vec3::default(), Vec3::new(0.0, 0.0, -1.0));
        let h = s.hit(&r, 1e-4, f64::INFINITY).expect("should hit");
        assert!((h.t - 4.0).abs() < 1e-9);
        assert_eq!(h.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn sphere_miss_and_behind() {
        let s = unit_sphere_at(-5.0);
        let up = Ray::new(Vec3::default(), Vec3::new(0.0, 1.0, 0.0));
        let back = Ray::new(Vec3::default(), Vec3::new(0.0, 0.0, 1.0));
        assert!(s.hit(&up, 1e-4, f64::INFINITY).is_none());
        assert!(s.hit(&back, 1e-4, f64::INFINITY).is_none());
    }

    const RED: Color = Color::new(1.0, 0.0, 0.0);
    const INF: f64 = f64::INFINITY;

    fn down_from(x: f64, y: f64, z: f64) -> Ray {
        Ray::new(Vec3::new(x, y, z), Vec3::new(0.0, -1.0, 0.0))
    }

    #[test]
    fn plane_hit_and_parallel_miss() {
        let p = Plane { point: Vec3::new(0.0, -1.0, 0.0), normal: Vec3::new(0.0, 1.0, 0.0), color: RED };
        let h = p.hit(&down_from(3.0, 2.0, -4.0), 1e-4, INF).unwrap();
        assert!((h.t - 3.0).abs() < 1e-9);
        assert_eq!(h.normal, Vec3::new(0.0, 1.0, 0.0));
        let flat = Ray::new(Vec3::default(), Vec3::new(1.0, 0.0, 0.0));
        assert!(p.hit(&flat, 1e-4, INF).is_none());
    }

    #[test]
    fn cube_faces_and_inside() {
        let c = Cube { center: Vec3::new(0.0, 0.0, -5.0), size: 2.0, color: RED };
        let front = c.hit(&Ray::new(Vec3::default(), Vec3::new(0.0, 0.0, -1.0)), 1e-4, INF).unwrap();
        assert!((front.t - 4.0).abs() < 1e-9);
        assert_eq!(front.normal, Vec3::new(0.0, 0.0, 1.0));
        let top = c.hit(&down_from(0.5, 3.0, -5.0), 1e-4, INF).unwrap();
        assert!((top.t - 2.0).abs() < 1e-9);
        assert_eq!(top.normal, Vec3::new(0.0, 1.0, 0.0));
        // Starting inside: hits far face.
        let inside = c.hit(&down_from(0.0, 0.0, -5.0), 1e-4, INF).unwrap();
        assert!((inside.t - 1.0).abs() < 1e-9);
        assert!(c.hit(&down_from(5.0, 3.0, -5.0), 1e-4, INF).is_none());
    }

    #[test]
    fn cylinder_side_cap_and_miss() {
        let cy = Cylinder { center: Vec3::new(0.0, 0.0, -5.0), radius: 1.0, height: 2.0, color: RED };
        let side = cy.hit(&Ray::new(Vec3::default(), Vec3::new(0.0, 0.0, -1.0)), 1e-4, INF).unwrap();
        assert!((side.t - 4.0).abs() < 1e-9);
        assert_eq!(side.normal, Vec3::new(0.0, 0.0, 1.0));
        let cap = cy.hit(&down_from(0.3, 5.0, -5.0), 1e-4, INF).unwrap();
        assert!((cap.t - 4.0).abs() < 1e-9);
        assert_eq!(cap.normal, Vec3::new(0.0, 1.0, 0.0));
        // Above the cylinder, shooting sideways: misses (beyond height).
        let high = Ray::new(Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(cy.hit(&high, 1e-4, INF).is_none());
    }

    #[test]
    fn closest_hit_picks_nearest() {
        let objs: Vec<Box<dyn Hittable>> = vec![Box::new(unit_sphere_at(-10.0)), Box::new(unit_sphere_at(-5.0))];
        let r = Ray::new(Vec3::default(), Vec3::new(0.0, 0.0, -1.0));
        let h = closest_hit(&objs, &r, 1e-4, f64::INFINITY).unwrap();
        assert!((h.t - 4.0).abs() < 1e-9);
    }
}
