use std::fs::File;
use std::io::{self, Write, BufWriter};
use super::avi;
use super::sim::*;
use super::config::*;
use super::yuv4mpeg2;

const DELTA_TIME: f32 = 1.0 / FPS as f32;
const VIDEO_OUTPUT_FILE_PATH: &str = "output.y4m";
const AUDIO_OUTPUT_FILE_PATH: &str = "output.pcm";

pub fn main() -> io::Result<()> {
    let frames_count: usize = (FPS as f32 * VIDEO_DURATION).round() as usize;
    let mut canvas = vec![BACKGROUND; CANVAS_WIDTH * CANVAS_HEIGHT];
    
    // Round instead of floor to avoid long-term drift
    let sound_samples = (DELTA_TIME * SOUND_SAMPLE_RATE as f32).round() as usize;
    let mut sound = vec![0.0; sound_samples];

    let mut state = State::new(CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32);
    
    let mut video_sink = BufWriter::new(File::create(VIDEO_OUTPUT_FILE_PATH)?);
    let mut audio_sink = BufWriter::new(File::create(AUDIO_OUTPUT_FILE_PATH)?);

    let mut y4m2 = yuv4mpeg2::Container::default();
    let mut avi = avi::Container::default();

    y4m2.start(&mut video_sink, CANVAS_WIDTH, CANVAS_HEIGHT, FPS)?;
    avi.start(CANVAS_WIDTH, CANVAS_HEIGHT, FPS);

    for frame_index in 0..frames_count {
        canvas.fill(BACKGROUND);
        state.render(&mut canvas, CANVAS_WIDTH);
        sound.fill(0.0);
        state.sound(&mut sound, SOUND_SAMPLE_RATE);

        y4m2.save_frame(&mut video_sink, &canvas)?;
        for sample in sound.iter() {
            audio_sink.write(&sample.to_le_bytes())?;
        }
        audio_sink.flush()?;
        avi.save_frame(&canvas, &sound)?;

        state.update(DELTA_TIME);
        let progress = ((frame_index + 1) as f32 / frames_count as f32 * 100.0).round() as usize;
        print!("Progress: {}%\r", progress);
        io::stdout().flush()?;
    }

    avi.finish("output.avi")?;
    
    // Flush the buffer
    video_sink.flush().map_err(|e| {
        io::Error::new(e.kind(), format!("Failed to flush file: {}", e))
    })?;
    audio_sink.flush()?;

    println!("[INFO]: Generated {} frames", frames_count);
    println!("[INFO]: Generated video file: `{}`", VIDEO_OUTPUT_FILE_PATH);
    println!("[INFO]: Generated audio file: `{}`", AUDIO_OUTPUT_FILE_PATH);
    Ok(())
}
