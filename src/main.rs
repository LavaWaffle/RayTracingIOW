mod vec3;
mod color;
mod ray;
mod hittable;
mod sphere;
mod hittable_list;
mod interval;
mod camera;

use crate::color::{Color, write_color};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

use std::fs::File;
use std::io::{BufWriter, Write, self};
use crate::camera::Camera;
use crate::hittable_list::HittableList;
use crate::interval::Interval;
use crate::sphere::Sphere;

fn main() -> io::Result<()>{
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

    cam.render(&world)?;

    Ok(())
}