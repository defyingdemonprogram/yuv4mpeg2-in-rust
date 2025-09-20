## Creating a Video with YUV4MPEG2

### Getting Started

1. **Preview in Real-Time**

   ```bash
   cargo run --release -- preview
   ```

2. **Render Video to Output File**

   ```bash
   cargo run --release -- render
   # Alternatively, after running cargo:
   ./target/release/yuv4mpeg2 render
   ```

Running these commands will generate a file named `output.y4m` in **YUV4MPEG2** format. You can play this file using VLC or most other video players.

### Demo Video Generated


https://github.com/user-attachments/assets/0657ff4c-b540-4290-a4ff-c8787a597347


(converted to mp4 so that github can render it)

### What It Means

* **YUV4MPEG2** – A simple video file format that stores uncompressed video frames in YUV color space.
* **YCbCr** – A color format where Y is brightness, and Cb/Cr are color components. It’s commonly used in video compression.

**Note**: We can conveert the video in the avi container using the ffmpeg. But output will be different.
```bash
ffmpeg -y -i output.y4m -f f32le -ar 48.0k -ac 1 -i output.pcm -c:v rawvideo -c:a pcm_f32le output.avi
```
### References

* [Netpbm - Wikipedia](https://en.wikipedia.org/wiki/Netpbm) – Defines simple graphics formats like PBM, PGM, and PPM.
* [YUV4MPEG2 - Wiki Multimedia](https://wiki.multimedia.cx/index.php/YUV4MPEG2) – Detailed info about the YUV4MPEG2 format.
* [YCbCr - Wikipedia](https://en.wikipedia.org/wiki/YCbCr) – Overview of the YCbCr color space used in video and images.
* [HSL and HSV - Wikipedia](https://en.wikipedia.org/wiki/HSL_and_HSV) - Overview of two most common cylindrical-coordinate representations of points in an RGB color model.
