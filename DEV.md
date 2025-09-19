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

### AVI File Format

The **AVI (Audio Video Interleave)** file format is a multimedia container developed by Microsoft, based on the **RIFF (Resource Interchange File Format)** specification. AVI files are widely used to store synchronized audio and video streams for playback, editing, and capture.

**FOURCCs**

FOURCCs are 32-bit codes made by combining four ASCII characters.

* Example: `'abcd'` → `0x64636261` (on little-endian systems)
* Valid FOURCCs may contain spaces (e.g., `' abc'`).
* FOURCCs are used throughout AVI to identify data chunks, stream types, list types, and more.

The RIFF file header is structured as follows:

* `'RIFF' fileSize fileType (data)`

  * `'RIFF'`: A literal FOURCC that marks the file as a RIFF format.
  * `fileSize`: A 4-byte value specifying the size of the file’s contents that follow. It includes `fileType` and `data`, but not the `'RIFF'` tag or the `fileSize` field itself.
  * `fileType`: A FOURCC indicating the type of RIFF file (e.g., `'AVI '` for AVI files).
  * `data`: The actual content of the file, composed of **chunks** and **lists** in any order.

A chunk follows this structure:

* `ckID ckSize ckData`

  * `ckID`: FOURCC representing the type of data.
  * `ckSize`: A 4-byte integer showing the size of `ckData`, excluding any padding.
  * `ckData`: The chunk’s data (padded to the nearest WORD boundary, though padding is not counted in `ckSize`).

A list follows this structure:

* `'LIST' listSize listType listData`

  * `'LIST'`: Literal FOURCC indicating a list.
  * `listSize`: Total size of `listType` and `listData`. Excludes `'LIST'` and `listSize` itself.
  * `listType`: FOURCC representing the list type.
  * `listData`: Contains one or more chunks and/or lists.

### RIFF Notation

To simplify structure descriptions, the following notation is used:

* Chunks: `ckID (ckData)`
* Lists: `'LIST' (listType (listData))`
* Optional elements appear in brackets: `[optionalElement]`

### AVI File RIFF Structure

AVI files are identified by the FOURCC `'AVI '` in the RIFF header. Every AVI file must include **two required LIST chunks**:

1. `'hdrl'`: Contains headers and stream format information.
2. `'movi'`: Contains the audio and video stream data.

An optional `'idx1'` chunk may also appear, providing index information for locating stream data.

Basic AVI structure:

```c
RIFF ('AVI '
      LIST ('hdrl' ... )
      LIST ('movi' ... )
      [ 'idx1' (<AVI Index>) ]
     )
```

Expanded structure with detailed subchunks:

```c
RIFF ('AVI '
      LIST ('hdrl'
            'avih' (<Main AVI Header>)
            LIST ('strl'
                  'strh' (<Stream Header>)
                  'strf' (<Stream Format>)
                  [ 'strd' (<Additional Header Data>) ]
                  [ 'strn' (<Stream Name>) ]
                  ...
                 )
            ...
           )
      LIST ('movi'
            {
              SubChunk |
              LIST ('rec '
                    SubChunk1
                    SubChunk2
                    ...
                   )
              ...
            }
           )
      [ 'idx1' (<AVI Index>) ]
     )
```

**`'hdrl'` – Header List**

Describes the general structure and stream configuration of the AVI file.

* `'avih'` – Main AVI header (`AVIMAINHEADER`)
* `'strl'` – One stream list per stream:

  * `'strh'` – Stream header (`AVISTREAMHEADER`)
  * `'strf'` – Stream format (e.g., `BITMAPINFO` or `WAVEFORMATEX`)
  * `[ 'strd' ]` – Codec-specific header data (optional)
  * `[ 'strn' ]` – Null-terminated stream name (optional)

**`'movi'` – Movie List**

Contains the audio and video stream data, which can be stored:

* As individual data **chunks**
* In grouped `'rec '` lists for interleaved (synchronized) playback — commonly used for CD-ROM distribution

Example:

```c
LIST ('movi'
      {
        '00wb' (Audio Data)
        '01dc' (Compressed Video Frame)
        LIST ('rec '
              '00wb' (...)
              '01dc' (...)
             )
        ...
      }
)
```

#### **Stream Chunk Identifiers**

Each chunk ID is a FOURCC made from:

* A **two-digit stream number** (e.g., `00`, `01`)
* A **two-character type code**:

  | Code | Description              |
  | ---- | ------------------------ |
  | `db` | Uncompressed video frame |
  | `dc` | Compressed video frame   |
  | `pc` | Palette change           |
  | `wb` | Audio data               |

Examples:

* `'00wb'`: Audio stream 0
* `'01dc'`: Compressed video stream 1

---

### **Stream and Format Headers**

* **Main Header (`'avih'`)**: Contains global info such as frame rate, resolution, and number of streams.

* **Stream Header (`'strh'`)**: Specifies stream type (audio/video), ID, flags, etc.

* **Format Chunk (`'strf'`)**:

  * For video: `BITMAPINFO` (may include palette)
  * For audio: `WAVEFORMATEX`

* **Additional Chunks**:

  * `'strd'`: Codec-specific configuration data (application-agnostic)
  * `'strn'`: Human-readable name for the stream

Stream chunks in `'hdrl'` are matched by their order:

* First `'strl'` → Stream 0
* Second `'strl'` → Stream 1
* ...

### **Optional / Special Chunks**

* **'JUNK'** chunks: Used for padding or alignment. Ignored by parsers.
* **'rec '** lists: Used for grouping interleaved data to enhance playback performance.
* **Palette Change (`'pc'`)**: Allows real-time palette updates. When used, the stream header must set the `AVISF_VIDEO_PALCHANGES` flag.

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
* [AVI File Format - Microsoft learn](https://learn.microsoft.com/en-us/windows/win32/directshow/avi-file-format)
