## YUV4MPEG2

**YUV4MPEG2** is a simple container format for storing uncompressed video frames in various YCbCr chroma subsampling schemes such as **4:2:0**, **4:2:2**, or **4:4:4**, primarily as an intermediate format for encoding (e.g., MPEG-2).

YCbCr is based on the observation that the human eye is more sensitive to changes in brightness (luma, *Y*) than in color (chroma, *Cb* and *Cr*). Therefore, every pixel has a luma sample, but groups of pixels may share chroma samples depending on the chosen subsampling.

### Data Format

* **Extension**: `.y4m`

#### File Header

A Y4M file begins with a plaintext header. The first 10 bytes are the signature:

```plaintext
YUV4MPEG2
```

This is followed by space-separated parameters, where the required ones specify **width**, **height**, and **frame rate**. Optional parameters may include:

* **`I` (Interlacing flag):**

  * `Ip` → **Progressive** (frames stored as full images, no interlacing).
  * `It` → **Top field first** (first field contains even lines, displayed before odd lines).
  * `Ib` → **Bottom field first** (first field contains odd lines, displayed before even lines).
  * `Im` → **Mixed modes** (interlacing mode defined per-frame in the FRAME header).
=
**Example header:**

```plaintext
YUV4MPEG2 W720 H480 F30:1 A1:1 C444
```
This describes a YUV4MPEG2 video with width 720, height 480, frame rate 30 fps, pixel aspect ratio 1:1, and 4:4:4 chroma sampling.
#### Frame Data

After the header, frames are stored sequentially. Each frame starts with:

```plaintext
FRAME
```

followed by optional parameters and a newline (`0x0A`).

In **C444 format** (no subsampling), frame data is laid out in **plane order**:

* all Y samples,
* followed by all Cb samples,
* followed by all Cr samples.

Thus, the storage looks like:

```plaintext
YYYY... CbCbCb... CrCrCr...
```

### References

* [YUV4MPEG2 - Wiki Multimedia](https://wiki.multimedia.cx/index.php/YUV4MPEG2)
* [yuv4mpeg2 - manned.org](https://manned.org/yuv4mpeg.5)
* [YCbCr - Wiki Multimedia](https://wiki.multimedia.cx/index.php/YCbCr)
* [Chroma Subsampling — Wikipedia](https://en.wikipedia.org/wiki/Chroma_subsampling)
* [MPEG-2 — Wikipedia](https://en.wikipedia.org/wiki/MPEG-2)
