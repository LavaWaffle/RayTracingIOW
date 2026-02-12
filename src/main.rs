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
            let r = (x as f64) / ((width - 1) as f64);
            let g = (y as f64) / ((height - 1) as f64);
            let b = (1.0 - r) * (1.0 - g);

            let r_int = (r * 255.999) as u8;
            let g_int = (g * 255.999) as u8;
            let b_int = (b * 255.999) as u8;

            writeln!(writer, "{} {} {}", r_int, g_int, b_int)?;
        }
    }

    writer.flush()?;
    println!("\nFinished creating ppm file!");
    Ok(())
}
