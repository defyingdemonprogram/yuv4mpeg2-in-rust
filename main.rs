use std::fs::File;
use std::io::{self, Write, BufWriter};

const CANVAS_WIDTH: usize = 800;
const CANVAS_HEIGHT: usize = 600;
const RECT_WIDTH: u32 = 40;
const RECT_HEIGHT: u32 = 40;
const RECT_VEL: f32 = 1000.0;
const RECTS_CAP: usize = 100;
const RECT_AREA_THRESHOLD: f32 = 10.0;
const FPS: usize = 30;
const DELTA_TIME: f32 = 1.0 / FPS as f32;
const VIDEO_DURATION: f32 = 10.0;
const OUTPUT_FILE_PATH: &str = "output.y4m";
const BACKGROUND: u32 = 0x181818;
const SPLIT_REDUCE_FACTOR: f32 = 0.90;

#[derive(Default)]
struct Frame {
    y_plane: Vec<u8>,
    cb_plane: Vec<u8>,
    cr_plane: Vec<u8>,
}

struct Rect {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    w: f32,
    h: f32,
}

#[derive(Copy, Clone)]
enum Orient {
    Vert,
    Horz,
}

impl Rect {
    fn hitbox(&self) -> (i32, i32, u32, u32) {
        (self.x as i32, self.y as i32, self.w as u32, self.h as u32)
    }

    fn area(&self) -> f32 {
        self.w * self.h
    }

    fn split(self, orient: Orient) -> (Rect, Rect) {
        use Orient::*;
        match orient {
            Vert => {
                let left = Rect {
                    x: self.x,
                    y: self.y,
                    dx: self.dx,
                    dy: -self.dy,
                    w: self.w * SPLIT_REDUCE_FACTOR,
                    h: self.h * SPLIT_REDUCE_FACTOR,
                };

                let right = Rect {
                    x: self.x,
                    y: self.y,
                    dx: -self.dx,
                    dy: -self.dy,
                    w: self.w * SPLIT_REDUCE_FACTOR,
                    h: self.h * SPLIT_REDUCE_FACTOR,
                };
                (left, right)
            },
            Horz => {
                let left = Rect {
                    x: self.x,
                    y: self.y,
                    dx: -self.dx,
                    dy: self.dy,
                    w: self.w * SPLIT_REDUCE_FACTOR,
                    h: self.h * SPLIT_REDUCE_FACTOR,
                };

                let right = Rect {
                    x: self.x,
                    y: self.y,
                    dx: -self.dx,
                    dy: -self.dy,
                    w: self.w * SPLIT_REDUCE_FACTOR,
                    h: self.h * SPLIT_REDUCE_FACTOR,
                };
                (left, right)
            }
        }
    }

    fn update(&mut self) -> Option<Orient> {
        let nx = self.x + self.dx * RECT_VEL * DELTA_TIME;
        let ny = self.y + self.dy * RECT_VEL * DELTA_TIME;

        if nx + self.w >= CANVAS_WIDTH as f32 || nx <= 0.0 {
            return Some(Orient::Horz);
        }
        if ny + self.h >= CANVAS_HEIGHT as f32 || ny <= 0.0 {
            return Some(Orient::Vert);
        }
        self.x = nx;
        self.y = ny;

        None
    }
}

fn hsl2rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let mut r = (((0.0 + h*6.0).rem_euclid(6.0) - 3.0).abs() - 1.0).clamp(0.0, 1.0);
    let mut g = (((4.0 + h*6.0).rem_euclid(6.0) - 3.0).abs() - 1.0).clamp(0.0, 1.0);
    let mut b = (((2.0 + h*6.0).rem_euclid(6.0) - 3.0).abs() - 1.0).clamp(0.0, 1.0);
    let t = 1.0-(2.0*l-1.0).abs();
    r = l + s * (r - 0.5) * t;
    g = l + s * (g - 0.5) * t;
    b = l + s * (b - 0.5) * t;
    (r, g, b)
}
fn fill_gradient_rect_rgb(canvas: &mut [u32], canvas_stride: usize, rect: (i32, i32, u32, u32)) {
    let w = canvas_stride as i32;
    let h = canvas.len() as i32 / w;
    let (rx, ry, rw, rh) = rect;

    for dy in 0..rh {
        for dx in 0..rw {
            let x = rx + dx as i32;
            let y = ry + dy as i32;

            if (0..w).contains(&x) && (0..h).contains(&y) {
                let u = x as f32 / w as f32;
                let v = y as f32 / h as f32;
                let (rf, gf, bf) = hsl2rgb((u + v) * 2.0, 1.0, 0.80);                 

                canvas[(y as usize)*canvas_stride + x as usize] = 
                    ((rf * 255.0) as u32) << (8*2) |
                    ((gf * 255.0) as u32) << (8*1) |
                    ((bf * 255.0) as u32) << (8*0);
            }
        }
    }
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

fn fill_rect_rgb(canvas: &mut [u32], canvas_stride: usize, rect: (i32, i32, u32, u32), color: u32) {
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

struct State {
    rects: Vec<Rect>,
    to_split: Vec<(usize, Orient)>,
}

impl State {
    fn new() -> Self {
        let mut rects = Vec::new();
        rects.push(Rect {
            x: 30.0, y: 100.0,
            dx: 0.7, dy: 0.8,
            w: RECT_WIDTH as f32, h: RECT_HEIGHT as f32
        });
        Self {
            rects,
            to_split: Vec::new(),
        }
    }

    fn render(&self, canvas: &mut [u32], canvas_stride: usize) {
        for rect in self.rects.iter() {
            fill_gradient_rect_rgb(canvas, canvas_stride, rect.hitbox());
        }
    }

    fn update(&mut self) {
        for (index, rect) in self.rects.iter_mut().enumerate() {
            if let Some(orient) = rect.update() {
                self.to_split.push((index, orient));
            }
        }

        for (index, orient) in self.to_split.iter().rev() {
            let rect = self.rects.remove(*index);
            let (left, right) = rect.split(*orient);

            if self.rects.len() < RECTS_CAP && left.area() >= RECT_AREA_THRESHOLD {
                self.rects.push(left);
            }
            if self.rects.len() < RECTS_CAP && right.area() >= RECT_AREA_THRESHOLD {
                self.rects.push(right);
            }
        }
        self.to_split.clear();
    }
}

fn main() -> io::Result<()> {
    let frames_count: usize = (FPS as f32 * VIDEO_DURATION).floor() as usize;
    let mut canvas = vec![BACKGROUND; CANVAS_WIDTH*CANVAS_HEIGHT];
    let mut state = State::new();
    let mut frame = Frame::default();
    
    let mut sink = BufWriter::new(File::create(OUTPUT_FILE_PATH)?);
    writeln!(&mut sink, "YUV4MPEG2 W{} H{} F{}:1 Ip A1:1 C444", CANVAS_WIDTH, CANVAS_HEIGHT, FPS)?;

    fill_rect_rgb(&mut canvas, CANVAS_WIDTH, (0, 0, CANVAS_WIDTH as u32, CANVAS_HEIGHT as u32), BACKGROUND);
    for frame_index in 0..frames_count {
        canvas.fill(BACKGROUND);
        state.render(&mut canvas, CANVAS_WIDTH);
        // Convert to YCbCr frame
        canvas_as_frame(&canvas, &mut frame);
        save_as_frame(&mut sink, &frame)?;

        state.update();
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
