use crate::Ray;
use crate::hittable::{HitRecord, Hittable};

pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    pub fn new_empty() -> HittableList {
        HittableList { objects: vec![] }
    }
    pub fn new_one(object: Box<dyn Hittable>) -> HittableList {
        let mut objects: Vec<Box<dyn Hittable>> = Vec::new();
        objects.push(object);
        HittableList { objects }
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }
    pub fn add(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }

    pub fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut final_hit: Option<HitRecord> = None;
        let mut closest_so_far = t_max;

        for object in &self.objects {
            if let Some(hit) = object.hit(r, t_min, closest_so_far) {
                closest_so_far = hit.t;
                final_hit = Some(hit);
            }
        }

        final_hit
    }
}