use std::fs::File;
use std::io::{BufWriter, Write, self};
use crate::color::{write_color, Color};
use crate::hittable_list::HittableList;
use crate::interval::Interval;
use crate::ray::Ray;
use crate::utils::INFINITY;
use crate::vec3::{Point3, Vec3};


pub struct Camera {
    pub aspect_ratio: f64, // Image Width / Image Height
    pub image_width: u32,

    image_height: u32,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}

impl Camera {
    pub fn render(&mut self, world: &HittableList) -> io::Result<()> {
        self.initialize();

        // Render loop
        let file = File::create("./out.ppm")?;
        let mut writer = BufWriter::new(file);

        println!("Creating test ppm file");
        writeln!(writer, "P3\n{} {}\n255", self.image_width, self.image_height)?;

        for y in 0..self.image_height {
            print!("\rScan lines remaining: {} ", self.image_height - y - 1);
            io::stdout().flush()?;
            for x in 0..self.image_width {
                let pixel_center = self.pixel00_loc +
                    (x as f64 * self.pixel_delta_u) + (y as f64 * self.pixel_delta_v);
                let ray_direction = pixel_center - self.center;
                let r = Ray::new(self.center, ray_direction);

                let pixel_color = Self::ray_color(&r, &world);
                write_color(&mut writer, pixel_color)?;
            }
        }

        writer.flush()?;
        println!("\nFinished creating ppm file!");

        Ok(())
    }

    fn initialize(&mut self) {
        // Image
        let aspect_ratio = self.aspect_ratio;
        let image_width = self.image_width;
        let image_height: u32 = ((image_width as f64 / aspect_ratio) as u32).max(1);

        // Camera
        let center = Point3::new(0.0, 0.0, 0.0);
        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (image_width as f64 / image_height as f64);

        // View UV
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        // UV Deltas
        let pixel_delta_u = viewport_u / image_width as f64;
        let pixel_delta_v = viewport_v / image_height as f64;

        // Upper Left Pixel
        let viewport_upper_left = center - Vec3::new(0.0, 0.0, focal_length) - viewport_u/2.0 - viewport_v/2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        self.aspect_ratio = aspect_ratio;
        self.image_width = image_width;
        self.image_height = image_height;
        self.center = center;
        self.pixel00_loc = pixel00_loc;
        self.pixel_delta_u = pixel_delta_u;
        self.pixel_delta_v = pixel_delta_v;
    }
    fn ray_color(r: &Ray, world: &HittableList) -> Color  {
        // Check for intersection with all objects
        if let Some(rec) = world.hit(r, Interval::new(0.0, INFINITY)) {
            return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
        }

        // No intersection, draw background
        let unit_direction = Vec3::unit_vector(&r.direction);
        let t = 0.5 * (unit_direction.y + 1.0);

        (1.0 - t) * Color::new(1.0, 1.0, 1.0)
            + t * Color::new(0.5, 0.7, 1.0)
    }
}

impl Default for Camera {
    fn default() -> Camera {
        Camera {
            aspect_ratio: 1.0,
            image_width: 1,
            image_height: 1,
            center: Point3::new(0.0, 0.0, 0.0),
            pixel00_loc: Point3::new(0.0, 0.0, 0.0),
            pixel_delta_u: Vec3::new(0.0, 0.0, 0.0),
            pixel_delta_v: Vec3::new(0.0, 0.0, 0.0),
        }
    }
}