use std::fs::File;
use std::io;
use std::io::{Write, BufWriter};

const CANVAS_WIDTH: usize = 800;
const CANVAS_HEIGHT: usize = 600;
const RECT_WIDTH: u32 = 40;
const RECT_HEIGHT: u32 = 40;
const FPS: usize = 30;
const VIDEO_DURATION: f32 = 10.0;
const OUTPUT_FILE_PATH: &str = "output.y4m";
const FOREGROUND: u32 = 0x181818;
const BACKGROUND: u32 = 0xAA9999;


#[derive(Default)]
struct Frame {
    y_plane: Vec<u8>,
    cb_plane: Vec<u8>,
    cr_plane: Vec<u8>,
}

fn convert_rgb_to_ycbcr(pixel: u32) -> (u8, u8, u8) { 
    let rf = ((pixel >> 8*2) & 0xFF) as f32;
    let gf = ((pixel >> 8*1) & 0xFF) as f32;
    let bf = ((pixel >> 8*0) & 0xFF) as f32;
    let y =  16.0  + (65.481  * rf + 128.553 * gf + 24.966 * bf) / 255.0;
    let cb = 128.0 + (-37.797 * rf - 74.203  * gf + 112.0  * bf) / 255.0;
    let cr = 128.0 + (112.0   * rf - 93.786  * gf - 18.214 * bf) / 255.0;
    (
        y.round().clamp(16.0, 235.0) as u8,
        cb.round().clamp(16.0, 240.0) as u8,
        cr.round().clamp(16.0, 240.0) as u8,
    )
}

fn fill_rect_rba(canvas: &mut [u32], canvas_stride: usize, rect: (i32, i32, u32, u32), color: u32) {
    let w = canvas_stride as i32;
    let h = canvas.len() as i32 / w;
    let (rx, ry, rw, rh) = rect;

    for dy in 0..rh {
        for dx in 0..rw {
            let x = rx + dx as i32;
            let y = ry + dy as i32;

            if (0..w).contains(&x) && (0..h).contains(&y) {
                canvas[(y as usize)*canvas_stride + x as usize] = color;
            }
        }
    }
}

fn canvas_as_frame(canvas: &[u32], frame: &mut Frame) {
    frame.y_plane.clear();
    frame.cb_plane.clear();
    frame.cr_plane.clear();
    for pixel in canvas {
        let (y, cb, cr) = convert_rgb_to_ycbcr(*pixel);
        frame.y_plane.push(y);
        frame.cb_plane.push(cb);
        frame.cr_plane.push(cr);
    }
}

fn save_as_frame(sink: &mut impl Write, frame: &Frame) -> io::Result<()> {
    writeln!(sink, "FRAME")?;
    sink.write_all(&frame.y_plane)?;
    sink.write_all(&frame.cb_plane)?;
    sink.write_all(&frame.cr_plane)?;
    Ok(())
}

fn main() -> io::Result<()> {
    let frames_count: usize = (FPS as f32 * VIDEO_DURATION).floor() as usize;
    let mut canvas: [u32; CANVAS_WIDTH*CANVAS_HEIGHT] = [BACKGROUND; CANVAS_WIDTH*CANVAS_HEIGHT];
    let mut frame: Frame = Frame::default();
    
    let mut sink = BufWriter::new(File::create(OUTPUT_FILE_PATH)?);
    writeln!(&mut sink, "YUV4MPEG2 W{} H{} F{}:1 Ip A1:1 C444", CANVAS_WIDTH, CANVAS_HEIGHT, FPS)?;
    let mut rect_x: i32 = 0;
    let mut rect_y: i32 = 0;
    let mut dx: i32 = 10;
    let mut dy: i32 = 10;

    
    for frame_index in 0..frames_count {

        fill_rect_rba(&mut canvas, CANVAS_WIDTH, (rect_x, rect_y, RECT_WIDTH, RECT_HEIGHT), FOREGROUND);
        // Convert to YCbCr frame
        canvas_as_frame(&canvas, &mut frame);
        save_as_frame(&mut sink, &frame)?;

        // Erase rectangle (draw background)
        fill_rect_rba(&mut canvas, CANVAS_WIDTH, (rect_x, rect_y, RECT_WIDTH, RECT_HEIGHT), BACKGROUND);

        // Update position
        rect_x += dx;
        rect_y += dy;
        if rect_x < 0 || rect_x + RECT_WIDTH as i32 > CANVAS_WIDTH as i32 {
            dx *= -1;
        }
        if rect_y < 0 || rect_y + RECT_HEIGHT as i32 > CANVAS_HEIGHT as i32 {
            dy *= -1;
        }

        let progress = (frame_index as f32 / frames_count as f32 * 100.0).round() as usize;
        print!("Progress: {}%\r", progress);
        io::stdout().flush()?;
    }

    // Flush the buffer
    sink.flush().map_err(|e| {
        io::Error::new(e.kind(), format!("Failed to flush file: {}", e))
    })?;

    println!("[INFO]: Generated {} frames", frames_count);
    println!("[INFO]: Generated output file: `{}`", OUTPUT_FILE_PATH);
    Ok(())
}
