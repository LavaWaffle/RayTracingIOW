mod vec3;
mod color;
mod ray;

use crate::color::{Color, write_color};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

use std::fs::File;
use std::io::{BufWriter, Write, self};

fn hit_sphere(center: Point3, radius: f64, r: Ray) -> f64 {
    let oc = center - r.origin();
    let a = r.direction().length_squared();
    let half_b = oc.dot(r.direction());
    let c = oc.length_squared() - radius * radius;
    let discriminant = half_b  * half_b - a * c;

    if discriminant < 0.0 {
        -1.0
    } else {
        (half_b - discriminant.sqrt()) / a
    }
}

fn ray_color(r: Ray) -> Color {
    let c_origin = Point3::new(0.0, 0.0, -1.0);
    let t = hit_sphere(c_origin, 0.5, r);
    if t > 0.0 {
        // Hit Circle
        let n = (r.at(t)  - c_origin).unit_vector();
        return 0.5 * Color::new(n.x+1.0, n.y+1.0, n.z+1.0);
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

            let pixel_color = ray_color(r);
            write_color(&mut writer, pixel_color)?;
        }
    }

    writer.flush()?;
    println!("\nFinished creating ppm file!");
    Ok(())
}