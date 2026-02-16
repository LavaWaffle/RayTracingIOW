use crate::vec3::Vec3;

use std::fs::File;
use std::io::{BufWriter, Write};
use crate::interval::Interval;

pub type Color = Vec3;

pub fn write_color(writer: &mut BufWriter<File>, color: Color) -> std::io::Result<()> {

    // Translate the [0,1] component values to the byte range [0,255].
    let intensity = Interval::new(0.0, 0.999);
    let r_byte = (256.0 * intensity.clamp(color.x)) as u8;
    let g_byte = (256.0 * intensity.clamp(color.y)) as u8;
    let b_byte = (255.0 * intensity.clamp(color.z)) as u8;

    writeln!(writer, "{} {} {}", r_byte, g_byte, b_byte)?;

    Ok(())
}