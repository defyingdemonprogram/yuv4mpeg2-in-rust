use std::fs::File;
use std::io::{self, Write, BufWriter};
use std::slice;
use super::avi;
use sim::*;
use super::config::*;

const DELTA_TIME: f32 = 1.0 / FPS as f32;
const VIDEO_OUTPUT_FILE_PATH: &str = "output.y4m";
const AUDIO_OUTPUT_FILE_PATH: &str = "output.pcm";

#[derive(Default)]
struct FrameYCbCr {
    y_plane: Vec<u8>,
    cb_plane: Vec<u8>,
    cr_plane: Vec<u8>,
}

#[derive(Default)]
struct FrameBGR24 {
    pixels: Vec<u8>,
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

fn canvas_as_frame_bgr24(canvas: &[u32], frame: &mut FrameBGR24) {
    frame.pixels.clear();
    for pixel in canvas {
        let r = ((pixel >> (8*2)) & 0xFF) as u8;
        let b = ((pixel >> (8*0)) & 0xFF) as u8;
        let g = ((pixel >> (8*1)) & 0xFF) as u8;
        frame.pixels.push(b);
        frame.pixels.push(g);
        frame.pixels.push(r);
    }
}

fn canvas_as_frame_ycbcr(canvas: &[u32], frame: &mut FrameYCbCr) {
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

fn save_video_frame_avi(sink: &mut impl Write, frame: &FrameBGR24) -> io::Result<()> {
    avi::write_chunk(sink, &avi::Chunk {
        id: avi::FOURCC::from_str("00dc").unwrap(),
        content: &frame.pixels,
    })
}

fn save_audio_frame_avi(sink: &mut impl Write, sound: &[f32]) -> io::Result<()> {
    avi::write_chunk(sink, &avi::Chunk {
        id: avi::FOURCC::from_str("01wb").unwrap(),
        content: unsafe {
            slice::from_raw_parts(sound.as_ptr() as *const u8, sound.len()*size_of::<f32>())
        }
    })
}

fn save_frame_yuv4mpeg2(sink: &mut impl Write, frame: &FrameYCbCr) -> io::Result<()> {
    writeln!(sink, "FRAME")?;
    sink.write_all(&frame.y_plane)?;
    sink.write_all(&frame.cb_plane)?;
    sink.write_all(&frame.cr_plane)?;
    Ok(())
}

pub fn main() -> io::Result<()> {
    let frames_count: usize = (FPS as f32 * VIDEO_DURATION).floor() as usize;
    let mut canvas = vec![BACKGROUND; CANVAS_WIDTH*CANVAS_HEIGHT];
    let mut sound = vec![0.0; (DELTA_TIME * SOUND_SAMPLE_RATE as f32).floor() as usize];
    let mut state = State::new(CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32);
    let mut movi: Vec<u8> = Vec::new();

    let mut frame_ycbcr = FrameYCbCr::default();
    let mut frame_bgr24 = FrameBGR24::default();
    
    let mut video_sink = BufWriter::new(File::create(VIDEO_OUTPUT_FILE_PATH)?);
    let mut audio_sink = BufWriter::new(File::create(AUDIO_OUTPUT_FILE_PATH)?);
    writeln!(&mut video_sink, "YUV4MPEG2 W{} H{} F{}:1 Ip A1:1 C444", CANVAS_WIDTH, CANVAS_HEIGHT, FPS)?;

    for frame_index in 0..frames_count {
        canvas.fill(BACKGROUND);
        state.render(&mut canvas, CANVAS_WIDTH);
        // Convert to YCbCr frame
        canvas_as_frame_ycbcr(&canvas, &mut frame_ycbcr);
        canvas_as_frame_bgr24(&canvas, &mut frame_bgr24);
        save_frame_yuv4mpeg2(&mut video_sink, &frame_ycbcr)?;
        save_video_frame_avi(&mut movi, &frame_bgr24)?;

        sound.fill(0.0);
        state.sound(&mut sound, SOUND_SAMPLE_RATE);
        for sample in sound.iter() {
            audio_sink.write(&sample.to_le_bytes())?;
        }
        save_audio_frame_avi(&mut movi, &sound)?;

        state.update(DELTA_TIME);
        let progress = (frame_index as f32 / frames_count as f32 * 100.0).round() as usize;
        print!("Progress: {}%\r", progress);
        io::stdout().flush()?;
    }

    avi::fabricate_avi_file("output.avi", &movi, frames_count)?;
    // Flush the buffer
    video_sink.flush().map_err(|e| {
        io::Error::new(e.kind(), format!("Failed to flush file: {}", e))
    })?;

    println!("[INFO]: Generated {} frames", frames_count);
    println!("[INFO]: Generated video file: `{}`", VIDEO_OUTPUT_FILE_PATH);
    println!("[INFO]: Generated audio file: `{}`", AUDIO_OUTPUT_FILE_PATH);
    Ok(())
}
