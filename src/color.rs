use crate::vec3::Vec3;

use std::fs::File;
use std::io::{BufWriter, Write};
use crate::interval::Interval;

pub type Color = Vec3;

pub fn linear_to_gamma(linear_component: f64) -> f64 {
    if linear_component > 0.0 {
        return linear_component.sqrt();
    }
    0.0
}

pub fn write_color(writer: &mut BufWriter<File>, color: Color) -> std::io::Result<()> {
    // Linear to Gamma tranform
    let r = linear_to_gamma(color.x);
    let g = linear_to_gamma(color.y);
    let b = linear_to_gamma(color.z);

    // Translate the [0,1] component values to the byte range [0,255].
    let intensity = Interval::new(0.0, 0.999);
    let r_byte = (256.0 * intensity.clamp(r)) as u8;
    let g_byte = (256.0 * intensity.clamp(g)) as u8;
    let b_byte = (255.0 * intensity.clamp(b)) as u8;

    writeln!(writer, "{} {} {}", r_byte, g_byte, b_byte)?;

    Ok(())
}