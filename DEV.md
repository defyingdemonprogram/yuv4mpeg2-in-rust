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

### **RGB to YCbCr Conversion**

**Input:**

* $R, G, B \in [0, 255]$ (8-bit RGB values)

**Output (BT.601, Studio Range):**

* $Y \in [16, 235]$
* $Cb, Cr \in [16, 240]$

$$
\begin{aligned}
Y  &= 16.0 + \frac{65.481 \cdot R + 128.553 \cdot G + 24.966 \cdot B}{255.0} \\
Cb &= 128.0 + \frac{-37.797 \cdot R - 74.203 \cdot G + 112.0 \cdot B}{255.0} \\
Cr &= 128.0 + \frac{112.0 \cdot R - 93.786 \cdot G - 18.214 \cdot B}{255.0}
\end{aligned}
$$

### **HSL to RGB Conversion**

**Input:**

* $H \in [0^\circ, 360^\circ)$ — hue in degrees
* $S \in [0, 1]$ — saturation
* $L \in [0, 1]$ — lightness

**Output:**

* $R, G, B \in [0, 255]$

**Step 1: Compute Chroma (C)**

$$
C = (1 - |2L - 1|) \cdot S
$$

**Step 2: Compute X**

$$
X = C \cdot \left(1 - \left| \left(\frac{H}{60} \mod 2\right) - 1 \right| \right)
$$

**Step 3: Compute m**

$$
m = L - \frac{C}{2}
$$

**Step 4: Determine temporary RGB components $(R', G', B')$**

$$
(R', G', B') = 
\begin{cases}
(C, X, 0) & \text{if } 0^\circ \leq H < 60^\circ \\
(X, C, 0) & \text{if } 60^\circ \leq H < 120^\circ \\
(0, C, X) & \text{if } 120^\circ \leq H < 180^\circ \\
(0, X, C) & \text{if } 180^\circ \leq H < 240^\circ \\
(X, 0, C) & \text{if } 240^\circ \leq H < 300^\circ \\
(C, 0, X) & \text{if } 300^\circ \leq H < 360^\circ \\
\end{cases}
$$

**Step 5: Final RGB values**

$$
\begin{aligned}
R &= (R' + m) \cdot 255 \\
G &= (G' + m) \cdot 255 \\
B &= (B' + m) \cdot 255
\end{aligned}
$$

Clamp final $R, G, B$ to the \[0, 255] range.

### Foreign Function Interface
**Foreign Function Interface (FFI)** in Rust allows interoperability between Rust and other programming languages, most commonly C. Rust's FFI enables calling functions written in C (or exposing Rust functions to C), making it ideal for performance-critical applications, system-level programming, or reusing existing C libraries.


**Why Use FFI in Rust?**
* **Interoperability**: Use mature C libraries in Rust projects without rewriting them.
* **Performance**: Combine Rust’s safety and modern syntax with the speed of native C code.
* **Portability**: Interface with platform APIs or legacy systems written in other languages.

### References

* [YUV4MPEG2 - Wiki Multimedia](https://wiki.multimedia.cx/index.php/YUV4MPEG2)
* [yuv4mpeg2 - manned.org](https://manned.org/yuv4mpeg.5)
* [YCbCr - Wiki Multimedia](https://wiki.multimedia.cx/index.php/YCbCr)
* [Chroma Subsampling — Wikipedia](https://en.wikipedia.org/wiki/Chroma_subsampling)
* [MPEG-2 — Wikipedia](https://en.wikipedia.org/wiki/MPEG-2)
* [HSL and HSV - Wikipedia](https://en.wikipedia.org/wiki/HSL_and_HSV)
* [Foreign Function Interface - Rust Documentation](https://doc.rust-lang.org/nomicon/ffi.html)
* [std::os::raw - Rust Docs](https://doc.rust-lang.org/std/os/raw/index.html)
* [GLFW - Documentation](https://www.glfw.org/documentation.html)
* [PulseAudio - Freedesktop Documentation](https://www.freedesktop.org/wiki/Software/PulseAudio/Documentation/Developer/)
* [pacat-simple.c -- Example project](https://0pointer.de/lennart/projects/pulseaudio/doxygen/pacat-simple_8c-example.html)