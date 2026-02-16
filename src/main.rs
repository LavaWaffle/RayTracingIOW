mod vec3;
mod color;
mod ray;
mod hittable;
mod sphere;
mod hittable_list;
mod interval;

use crate::color::{Color, write_color};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

use std::fs::File;
use std::io::{BufWriter, Write, self};
use crate::hittable_list::HittableList;
use crate::interval::Interval;
use crate::sphere::Sphere;

fn ray_color(r: &Ray, world: &HittableList) -> Color {
    if let Some(rec) = world.hit(r, Interval::new(0.0, f64::INFINITY)) {
        return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
    }

    let unit_direction = Vec3::unit_vector(&r.direction);
    let t = 0.5 * (unit_direction.y + 1.0);

    (1.0 - t) * Color::new(1.0, 1.0, 1.0)
        + t * Color::new(0.5, 0.7, 1.0)
}

fn main() -> io::Result<()>{
    // Image
    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 400;
    let image_height: u32 = ((image_width as f64 / aspect_ratio) as u32).max(1);

    // World
    let mut world: HittableList = HittableList::new_empty();
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.0), 0.5
    )));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.5, -1.0), 100.0
    )));

    // Camera
    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f64 / image_height as f64);
    let camera_center = Point3::new(0.0,0.0,0.0);

    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    // UV deltas
    let pixel_delta_u = viewport_u / image_width as f64;
    let pixel_delta_v = viewport_v / image_height as f64;

    // Location of P(0,0)
    let viewport_upper_left = camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u/2.0 - viewport_v/2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    // Render loop
    let file = File::create("./out.ppm")?;
    let mut writer = BufWriter::new(file);

    println!("Creating test ppm file");
    writeln!(writer, "P3\n{} {}\n255", image_width, image_height)?;

    for y in 0..image_height {
        print!("\rScan lines remaining: {} ", image_height - y - 1);
        io::stdout().flush()?;
        for x in 0..image_width {
            let pixel_center = pixel00_loc + (x as f64 * pixel_delta_u) + (y as f64 * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;
            let r = Ray::new(camera_center, ray_direction);

            let pixel_color = ray_color(&r, &world);
            write_color(&mut writer, pixel_color)?;
        }
    }

    writer.flush()?;
    println!("\nFinished creating ppm file!");
    Ok(())
}