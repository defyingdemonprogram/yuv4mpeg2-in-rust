## Creating a Video with YUV4MPEG2

### Getting Started

1. **Preview in Real-Time**

   ```bash
   ./build
   ./yuv4mpeg2 preview
   ```

2. **Render Video to Output File**

   ```bash
   ./render.sh
   ```

Running these commands will generate a file named `output.y4m` in **YUV4MPEG2** format. You can play this file using VLC or most other video players.

### What It Means

* **YUV4MPEG2** – A simple video file format that stores uncompressed video frames in YUV color space.
* **YCbCr** – A color format where Y is brightness, and Cb/Cr are color components. It’s commonly used in video compression.

### References

* [Netpbm - Wikipedia](https://en.wikipedia.org/wiki/Netpbm) – Defines simple graphics formats like PBM, PGM, and PPM.
* [YUV4MPEG2 - Wiki Multimedia](https://wiki.multimedia.cx/index.php/YUV4MPEG2) – Detailed info about the YUV4MPEG2 format.
* [YCbCr - Wikipedia](https://en.wikipedia.org/wiki/YCbCr) – Overview of the YCbCr color space used in video and images.
* [HSL and HSV - Wikipedia](https://en.wikipedia.org/wiki/HSL_and_HSV) - Overview of two most common cylindrical-coordinate representations of points in an RGB color model.
