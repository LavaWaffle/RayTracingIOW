mod vec3;
mod color;
mod ray;
mod hittable;
mod sphere;
mod hittable_list;
mod interval;
mod camera;
mod utils;

use crate::ray::Ray;
use crate::vec3::Point3;
use crate::camera::Camera;
use crate::hittable_list::HittableList;
use crate::sphere::Sphere;

fn main() -> std::io::Result<()>{
    // World
    let mut world: HittableList = HittableList::new_empty();
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.0), 0.5
    )));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.5, -1.0), 100.0
    )));

    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 400;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.render(&world)?;

    Ok(())
}