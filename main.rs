use std::fs::File;
use std::io;
use std::io::{Write, BufWriter};

#[allow(dead_code)]
fn write_ppm_image(sink: &mut impl Write, pixels: &[u32], stride: usize) -> io::Result<()> {
    let w = stride;
    let h = pixels.len() / stride;
    write!(sink, "P6\n{} {} 255\n", w, h)?;
    for pixel in pixels {
        // 0xRRGGBB
        let r = ((pixel >> 8*2) & 0xFF) as u8;
        let g = ((pixel >> 8*1) & 0xFF) as u8;
        let b = ((pixel >> 8*0) & 0xFF) as u8;
        sink.write_all(&[r, g, b])?;
    }
    Ok(())
}

#[allow(dead_code)]
fn generate_uv_pattern(pixels: &mut [u32], stride: usize) {
    let w = stride;
    let h = pixels.len() / w;
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let r = (u*255.0) as u32;
            let g = (v*255.0) as u32;
            pixels[y*w + x] = (r << 8*2) | (g << 8*1);
        }
    }
}

fn convert_rgb_to_ycbcr((r, g, b): (u8, u8, u8)) -> (u8, u8, u8) {
    
    let rf = r as f32;
    let gf = g as f32;
    let bf = b as f32;
    let y =  16.0  + (65.481 * rf + 128.553 * gf + 24.966 * bf) / 255.0;
    let cb = 128.0 + (-37.797 * rf - 74.203 * gf + 112.0 * bf) / 255.0;
    let cr = 128.0 + (112.0  * rf - 93.786  * gf - 18.214 * bf) / 255.0;
    (
        y.round().clamp(16.0, 235.0) as u8,
        cb.round().clamp(16.0, 240.0) as u8,
        cr.round().clamp(16.0, 240.0) as u8,
    )
}

fn main() -> io::Result<()> {
    const WIDTH: usize = 800;
    const HEIGHT: usize = 600;
    const FPS: usize = 30;
    const DURATION: f32 = 2.0;
    let frames_count: usize = (FPS as f32 * DURATION).floor() as usize;

    let output_file_path = "output.y4m";
    let mut sink = BufWriter::new(File::create(output_file_path)?);
    writeln!(&mut sink, "YUV4MPEG2 W{} H{} F{}:1 Ip A1:1 C444", WIDTH, HEIGHT, FPS)?;

    let (red_y, red_cb, red_cr) = convert_rgb_to_ycbcr((255, 0, 0));
    for _ in 0..frames_count {
        writeln!(&mut sink, "FRAME")?;
        for _ in 0..WIDTH*HEIGHT {
            sink.write(&[red_y])?;
        }
        for _ in 0..WIDTH*HEIGHT {
            sink.write(&[red_cb])?;
        }
        for _ in 0..WIDTH*HEIGHT {
            sink.write(&[red_cr])?;
        }
    }

    // Flush the buffer
    sink.flush().map_err(|e| {
        io::Error::new(e.kind(), format!("Failed to flush file: {}", e))
    })?;

    println!("[INFO]: Generated {} frames", frames_count);
    println!("[INFO]: Generated output file: `{}`", output_file_path);
    Ok(())
}
