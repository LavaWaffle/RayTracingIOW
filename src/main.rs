use std::fs::File;
use std::io::Write;

fn main() {
    let width: u32 = 256;
    let height: u32 = 256;
    let mut data = String::from(&format!("P3\n{} {}\n255\n", width, height));

    println!("Creating test ppm file");

    for y in 0..height {
        for x in 0..width {
            let r = (x as f64) / ((width - 1) as f64);
            let g = (y as f64) / ((height - 1) as f64);
            let b = 0.0;

            let r_int = (r * 255.0) as u32;
            let g_int = (g * 255.0) as u32;
            let b_int = (b * 255.0) as u32;

            data.push_str(&format!("{} {} {}\n", r_int, g_int, b_int));
        }
    }

    let mut f = File::create("./out.ppm").expect("Should be able to create file");
    f.write_all(data.as_bytes()).expect("Should be able to write data");
    println!("Finished creating ppm file!");
}
