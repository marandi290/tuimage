# tuimage 🖼️🦀

> A fast, zero-dependency, offline HD Terminal User Interface (TUI) image viewer and gallery built in **Rust** specifically for **WezTerm**.

View, zoom, pan, and browse local images directly inside **WezTerm** in true, unpixelated native pixel resolution via the **iTerm2 Inline Image Protocol (`OSC 1337`)**.

---

## 🌟 Features

- **⚡ Native Rust Binary**: Compiles to a single standalone `tuimage.exe` with zero runtime dependencies.
- **🖼️ True HD Pixel Rendering (`OSC 1337`)**: Displays crisp, unpixelated photos and screenshots natively inside WezTerm.
- **📂 Automatic Gallery Browser**: Run `tuimage` in any folder (defaults to `.`), pass a folder (`tuimage photos/`), or pass a single file (`tuimage photo.png`) to browse all sibling images with <kbd>n</kbd> / <kbd>p</kbd>.
- **🔍 Smooth Zoom & Viewport Pan**: Zoom in/out up to 500% with <kbd>+</kbd> / <kbd>-</kbd> and pan around the image at native resolution using Arrow keys or <kbd>h</kbd>/<kbd>j</kbd>/<kbd>k</kbd>/<kbd>l</kbd>.
- **⌨️ Interactive Command Palette (<kbd>Ctrl+P</kbd>)**: Browse and run any action from a centered modal with <kbd>↑</kbd>/<kbd>↓</kbd> navigation and <kbd>Enter</kbd> execution.
- **🌗 Invert Colors Mode**: Negative / X-ray view with <kbd>Shift</kbd>+<kbd>I</kbd> (or `--invert`).
- **🧹 Clean Screen Restoration**: RAII terminal guard ensures alt-screen and raw mode always restore cleanly on exit.

---

## 🚀 Installation

### Requirements
- **[WezTerm](https://wezfurlong.org/wezterm/)** (for native `OSC 1337` HD rendering)

### Option 1: Scoop (Windows)
```powershell
scoop bucket add marandi290 https://github.com/marandi290/scoop-bucket
scoop install tuimage
```

### Option 2: Homebrew (macOS & Linux)
```bash
brew tap marandi290/tap
brew install tuimage
```

### Option 3: Download Prebuilt Binary (No Rust Required)
Download the latest archive for **Windows** or **Linux** from the [**Releases**](https://github.com/marandi290/tuimage/releases) page, extract `tuimage` (or `tuimage.exe`), and place it somewhere in your `PATH`.

### Option 4: Install via Cargo
```powershell
cargo install --git https://github.com/marandi290/tuimage
```

### Option 5: Build from Local Source
```powershell
git clone https://github.com/marandi290/tuimage.git
cd tuimage
cargo install --path .
```

Once installed, `tuimage` is available from any folder!

---

## 💻 CLI Usage

```powershell
# View all images in the current folder
tuimage

# Open a specific folder
tuimage assets/

# Open a single image file
tuimage assets/sample.png

# Start with inverted colors
tuimage assets/sample.png --invert

# Inspect image metadata only (dimensions, format, size)
tuimage assets/sample.png --info

# View help and options
tuimage --help
```

---

## ⌨️ Interactive Keyboard Controls

| Key | Action |
|:---:|:---|
| <kbd>Ctrl</kbd> + <kbd>P</kbd> or <kbd>?</kbd> | **Open / Close Command Palette** (<kbd>↑</kbd>/<kbd>↓</kbd> to select, <kbd>Enter</kbd> to run) |
| <kbd>Shift</kbd> + <kbd>I</kbd> | **Toggle Invert Colors** (Negative mode) |
| <kbd>+</kbd> / <kbd>=</kbd> | **Zoom In** (+25%) |
| <kbd>-</kbd> | **Zoom Out** (-25%) |
| <kbd>0</kbd> / <kbd>f</kbd> | **Reset Zoom** to Fit (100%) |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>←</kbd> <kbd>→</kbd> | **Pan Viewport** (or <kbd>h</kbd>, <kbd>j</kbd>, <kbd>k</kbd>, <kbd>l</kbd>) |
| <kbd>n</kbd> / <kbd>]</kbd> / <kbd>Space</kbd> | **Next Image** in gallery |
| <kbd>p</kbd> / <kbd>[</kbd> | **Previous Image** in gallery |
| <kbd>g</kbd> / <kbd>Home</kbd> | **Jump to First Image** |
| <kbd>G</kbd> / <kbd>End</kbd> | **Jump to Last Image** |
| <kbd>i</kbd> | **Toggle Metadata HUD** |
| <kbd>q</kbd> / <kbd>Esc</kbd> | **Quit** & restore original terminal screen |

---

## 🏗️ Project Structure

```text
tuimage-rs/
├── Cargo.toml              # Rust dependencies (clap, crossterm, image, base64)
├── src/
│   ├── main.rs             # CLI argument parser & entrypoint
│   ├── core/
│   │   ├── mod.rs          # Shared path normalization helper
│   │   ├── decoder.rs      # Image metadata & dimension reader
│   │   ├── scaler.rs       # Aspect-ratio terminal cell math
│   │   └── scanner.rs      # Directory scanner & natural sort gallery resolver
│   ├── render/
│   │   └── iterm.rs        # WezTerm HD inline image engine (OSC 1337 + zoom cropping)
│   └── ui/
│       ├── viewer.rs       # RAII terminal guard, event loop, & viewport controller
│       └── palette.rs      # Centered Command Palette (Ctrl+P) modal
├── assets/                 # Sample test images
└── README.md
```

### Supported Image Formats
`PNG`, `JPEG` / `JPG`, `WebP`, `GIF`, `BMP`, `TIFF`
