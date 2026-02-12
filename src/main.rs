mod vec3;
mod color;
use crate::color::{Color, write_color};

use std::fs::File;
use std::io::{BufWriter, Write, self};

fn main() -> std::io::Result<()>{
    let width: u32 = 256;
    let height: u32 = 256;

    let file = File::create("./out.ppm")?;

    let mut writer = BufWriter::new(file);

    println!("Creating test ppm file");

    writeln!(writer, "P3\n{} {}\n255", width, height)?;

    for y in 0..height {
        print!("\rScanlines remaining: {} ", height - y - 1);
        io::stdout().flush()?;
        for x in 0..width {
            let pixel_color = Color::new(
                (x as f64) / ((width - 1) as f64),
                (y as f64) / ((height - 1) as f64),
                0.0
            );

            write_color(&mut writer, pixel_color)?;
        }
    }

    writer.flush()?;
    println!("\nFinished creating ppm file!");
    Ok(())
}