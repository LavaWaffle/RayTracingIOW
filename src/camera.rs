use std::fs::File;
use std::io::{BufWriter, Write, self};
use crate::color::{write_color, Color};
use crate::hittable_list::HittableList;
use crate::interval::Interval;
use crate::ray::Ray;
use crate::utils::{random_f64, INFINITY};
use crate::vec3::{Point3, Vec3};


pub struct Camera {
    pub aspect_ratio: f64, // Image Width / Image Height
    pub image_width: u32,
    pub samples_per_pixel: u32, // Count of random samples per pixel
    pub max_depth: u32, // Max ray bounces

    image_height: u32,
    pixel_samples_scale: f64, // Color scale factor for a sum of pixel samples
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
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                for _ in 0..self.samples_per_pixel {
                    let r = self.get_ray(x as f64, y as f64);
                    pixel_color += Self::ray_color(&r, self.max_depth, &world);
                }

                write_color(&mut writer, pixel_color * self.pixel_samples_scale)?;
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

        // Sampling
        let samples_per_pixel = self.samples_per_pixel;
        let pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;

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
        self.samples_per_pixel = samples_per_pixel;
        self.pixel_samples_scale = pixel_samples_scale;
        self.center = center;
        self.pixel00_loc = pixel00_loc;
        self.pixel_delta_u = pixel_delta_u;
        self.pixel_delta_v = pixel_delta_v;
    }

    fn get_ray(&self, u: f64, v: f64) -> Ray {
        let offset = Self::sample_square();
        let pixel_sample = self.pixel00_loc
                    + ((u + offset.x) * self.pixel_delta_u)
                    + ((v + offset.y) * self.pixel_delta_v);

        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    fn sample_square() -> Vec3 {
        // [-.5, -.5] to [+.5, +.5]
        Vec3::new(random_f64() - 0.5, random_f64() - 0.5, 0.0)
    }

    fn ray_color(r: &Ray, depth: u32, world: &HittableList) -> Color  {
        // Depth override
        if depth <= 0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        // Check for intersection with all objects
        if let Some(rec) = world.hit(r, Interval::new(0.001, INFINITY)) {
            let direction = rec.normal + Vec3::random_unit_vector();
            return 0.5 * Self::ray_color(&Ray::new(rec.p, direction), depth-1, world);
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
            max_depth: 1,
            pixel_samples_scale: 1.0,
            samples_per_pixel: 2,
            center: Point3::new(0.0, 0.0, 0.0),
            pixel00_loc: Point3::new(0.0, 0.0, 0.0),
            pixel_delta_u: Vec3::new(0.0, 0.0, 0.0),
            pixel_delta_v: Vec3::new(0.0, 0.0, 0.0),
        }
    }
}