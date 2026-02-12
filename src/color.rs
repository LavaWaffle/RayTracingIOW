use crate::vec3::Vec3;

use std::fs::File;
use std::io::{BufWriter, Write};

pub type Color = Vec3;

pub fn write_color(writer: &mut BufWriter<File>, color: Color) -> std::io::Result<()> {
    // Translate the [0,1] component values to the byte range [0,255].
    let r_byte = (255.999 * color.x) as u8;
    let g_byte = (255.999 * color.y) as u8;
    let b_byte = (255.999 * color.z) as u8;

    writeln!(writer, "{} {} {}", r_byte, g_byte, b_byte)?;

    Ok(())
}