use crate::vec3::{Point3, Vec3};
use crate::ray::Ray;
use crate::hittable::{Hittable, HitRecord};
use crate::interval::Interval;

pub struct Sphere {
    center: Point3,
    radius: f64,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64) -> Self {
        // Ensure radius isn't negative, similar to fmax(0, radius)
        Self {
            center,
            radius: radius.max(0.0)
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<HitRecord> {
        let oc  = self.center - r.origin;
        let a = r.direction.length_squared();
        let half_b = Vec3::dot(&oc, r.direction);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();
        let mut root = (half_b - sqrt_d) / a;
        if !ray_t.surrounds(root) {
            root = (half_b + sqrt_d) / a;
            if !ray_t.surrounds(root) {
                return None;
            }
        }

        let p = r.at(root);
        let outward_normal = (p - self.center) / self.radius;

        let mut rec = HitRecord {
            t: root,
            p,
            front_face: false, // Temp
            normal: outward_normal, // Temp
        };

        rec.set_face_normal(r, outward_normal);

        Some(rec)
    }
}