# Gravingine Image Optimizer

A Windows image optimizer written in Rust, with a [Slint](https://slint.dev) UI in Slint's
Cosmic style. Drag & drop images or whole folders, pick the web formats you want, and get
smaller files.

## Features

- **Drag & drop** files or folders onto the window (or onto the `.exe` icon), or use *Add files* / *Add folder*.
- **Right-click → Optimize with Gravingine** on images and folders in Explorer (set up by the installer; on Windows 11 it's under *Show more options*). It opens the app with them added, ready to check the settings and optimize; nothing is optimized until you click *Optimize*.
- **One window**: starting the app again (the right-click menu, dropping on the `.exe`, the Start menu) brings the open window forward and adds the files to it. Files selected together arrive together (Explorer starts one copy per file; they're gathered for half a second), a single file opens its preview, and files added during a run wait until it finishes.
- Folders are scanned recursively; the folder structure is preserved in the output.
- **Presets** (top of the settings): Web, Smallest, Photos, Thumbnails, Lossless and Email set the output formats, their quality and resizing in one click. Change anything and the preset shows *Custom*; *Save as preset…* keeps your own (stored in `%APPDATA%\Gravingine Image Optimizer\presets.json`), which can be deleted again. Presets leave *Save to* as it is.
- **Output formats** (any combination, all encoded in one pass):
  | Format | Encoder | Notes |
  |---|---|---|
  | JPEG | mozjpeg (progressive, optimized scans) | Universal; transparency flattened onto white |
  | WebP | libwebp (lossy or lossless) | Supports transparency |
  | AVIF | ravif / rav1e | Smallest files, slower to encode |
  | PNG  | oxipng (lossless) | Re-compresses PNGs in place when not resized |
- **Resize** with presets: Thumbnails (230 × 230), Small (640 × 480), Medium (800 × 600), Large (1024 × 768), HD (1920 × 1080) and 4K (3840 × 2160), which fit the image within the size turned to its orientation (a portrait photo fits 480 × 640 for Small); or reduce to 25%, 50% or 75%; or a custom maximum width/height or percentage. The aspect ratio is kept and images are never enlarged (except SVGs, which are drawn at the size asked for).
- **Target file size** (e.g. "keep each file under 200 KB"): for JPEG, lossy WebP and AVIF, a binary search over quality picks the highest quality that fits (within 2 points, from 100% down to 10%; the quality sliders are set aside while a target is on). With *Skip files larger than the original* on, it also stays smaller than the original, so the output isn't thrown away. Tiles and the preview show the quality picked ("WebP 196.8 KB at 71%"); an image that doesn't fit even at 10% is still saved, at its smallest, and flagged in amber. PNG and lossless WebP aren't changed. Presets can include a target.
- **Color profile and metadata** (settings, under *Advanced settings* at the bottom):
  - *Color profile*: **Keep** (default) embeds a wide-gamut profile (Display P3, Adobe RGB...) in JPEG, WebP and PNG, so those photos keep their colors; an sRGB profile is left out since untagged images are read as sRGB anyway. AVIF, whose encoder can't embed a profile, is converted to sRGB. **Convert to sRGB** converts the pixels (with [moxcms](https://github.com/awxkee/moxcms)) and embeds no profile. Previews and thumbnails are color-managed either way.
  - *Metadata*: **Remove all** (default), **Keep, except location** (camera, lens, exposure, dates, author, copyright) or **Keep all** (with GPS). The EXIF block is rebuilt rather than copied: maker notes and the embedded thumbnail are always dropped, as are XMP and IPTC, and the pixel dimensions are updated. It counts toward a target file size.
  - EXIF orientation is always applied to the pixels (and never written), so photos come out upright. AVIF inputs' own profile and metadata aren't read.
- *Skip outputs larger than the original* so you never end up with a worse file (it doesn't apply to SVGs, whose outputs are conversions).
- *Clear images from the list once optimized* (under *Save to*): after a run, images that optimized cleanly leave the list and their savings go into the status line; images with errors or a missed target size stay, so you can look at them.
- File list as tiles: thumbnail with a status badge, file name and format, what will be produced (or the colored result) and where it was saved, with a progress bar while optimizing. On the right, *Original* and *Output* columns: dimensions and file size before, and the resized dimensions and smallest saved size after. Tick the images to process with their checkboxes; *Select all* / *Select none*.
- **Before / after preview**: adding a single image opens it straight away; otherwise clicking a tile (or its eye button) opens the original and an output side by side with a split line you drag across, both drawn at the same size so quality is what you compare. Before optimizing, it's a live preview: the current settings are encoded in memory (nothing is saved), and moving a slider or switching a format re-encodes it, so you can tune by eye and then click *Optimize*. Optimized images can switch between *Saved* (the files written) and *Preview*. Choose the format and the zoom (*Fit*, 25%, 50%, 75% or 100%; drag to pan when the picture is bigger than the view); Esc closes it. Every format can be previewed, AVIF included (decoded with [avif-decode](https://github.com/kornelski/avif-decode), pure Rust on the rav1d AV1 decoder).
- Parallel processing on all CPU cores, cancellable, with per-file and total savings, progress on the taskbar button, and a taskbar flash when a run finishes in the background.
- Settings are remembered between runs (`%APPDATA%\Gravingine Image Optimizer\settings.json`).
- *About* (top right): the Gravingine logo, version and build (commit and date), *Check for updates* (opens the GitHub releases), *Licenses* and *Source code*, and a footer with Gravitide and a link to gravitide.dev. *Licenses* lists the open-source parts used, with the Slint attribution its royalty-free license asks for.
- Slint UI (Cosmic style):
  - follows Windows' **light/dark mode**, live, and tints its accent from the Windows **accent color**; the title bar matches the window;
  - a scrolling settings pane: each output format (and resizing) is its own card with a tinted icon, a short description and a switch; a format's sliders slide open inside its card while it is switched on; *Target file size* and *Color profile and metadata* have a *How it works* link that opens a short guide;
  - the file list highlights while files are dragged over the window;
  - scales per monitor; icons are glyphs from the Windows icon font (Segoe Fluent Icons, or Segoe MDL2 Assets on Windows 10). The window and taskbar icon is the Gravingine logo.

Inputs: jpg, jpeg, jfif, png, webp, avif, gif, bmp, tif, tiff, ico, svg, svgz.

**SVG** (and gzipped SVGZ) files are converted to the chosen formats, drawn with [resvg](https://github.com/linebender/resvg):

- They're drawn at their own size (`width`/`height`, or the `viewBox`), or with resizing on, straight at the size it asks for, larger or smaller, so they stay sharp. At most 16,384 px a side (and 512 MB of pixels): a bigger SVG is drawn smaller, and its tile says so.
- Transparency is kept in PNG, WebP and AVIF; JPEG gets white behind it.
- Text uses the fonts installed on Windows (loaded the first time an SVG is opened).
- Only what's in the file is drawn: embedded images are, links to other files or the web aren't, so an SVG from elsewhere can't pull a file from your PC into an output.
- Their tiles show the output sizes without a percentage, and they're left out of the *Saved* total (the status line says "converted 3 SVGs").

## Output location

- **Default:** an `optimized` folder next to the images (for a dropped folder: `<folder>/optimized/…`).
  `optimized` folders are ignored when scanning, so re-dropping a folder is safe.
- **Custom folder:** `<custom>/<dropped folder name>/…`.

## Build & run

Requires the Rust toolchain (MSVC on Windows). `nasm` on `PATH` speeds up the JPEG/AVIF encoders.

```bash
cargo run --release
```

The binary is at `target/release/gravingine_image_optimizer.exe`.

```bash
cargo test     # encoder + pipeline tests
```

## Releases

`scripts/build-release.sh` runs the tests, builds the optimized binary and packages it (Git Bash):

```bash
scripts/build-release.sh   # add --skip-tests to only build and package
```

It writes to `dist/`, each with a `.sha256` checksum next to it:

- `gravingine-image-optimizer-v<version>-windows-x64-setup.exe`: the installer. It installs for
  the current user without admin rights (into `%LOCALAPPDATA%\Programs`), adds a Start menu
  shortcut and an optional desktop shortcut, and can be removed from *Settings › Apps*.
  Upgrading closes a running copy first. A ticked-by-default option adds *Optimize with
  Gravingine* to the right-click menu of images and folders (registry entries under
  `HKCU\Software\Classes`, removed on uninstall or when the option is unticked on an upgrade).
- `gravingine-image-optimizer-v<version>-windows-x64.zip`: the portable build (the exe, this
  README and the license).

The installer is built with [Inno Setup 6](https://jrsoftware.org/isinfo.php) from
`installer/gravingine.iss`; the script finds `ISCC.exe` on `PATH`, in `$ISCC` or in its default
install folders, and skips the installer if it isn't installed (`--require-installer` makes that
an error). To install it:

```bash
winget install JRSoftware.InnoSetup
```

The exe embeds the Gravingine logo (`res/gravingine.ico`) as its icon and its version information
(both added by `build.rs`). The installer uses the same icon.

To publish a release on GitHub, bump `version` in `Cargo.toml`, merge that, then push a matching
tag from `main`:

```bash
git tag v0.1.0
git push origin v0.1.0
```

The *Release* workflow (`.github/workflows/release.yml`) then checks the tag against
`Cargo.toml`, runs the same script on a Windows runner (installing Inno Setup if needed), and
publishes a GitHub release with the installer, the zip, their checksums and notes generated from
the merged pull requests. Neither the installer nor the exe is code-signed, so Windows SmartScreen
may warn on first launch.

## Project layout

- `ui/app.slint` – the whole window: settings cards, file list tiles, toolbar and footer (compiled by `build.rs` with the Cosmic style)
- `src/app.rs` – app state and behavior: adding images, thumbnails, selection, runs, window events
- `src/optimizer.rs` – decoding, resizing and encoding
- `src/svg.rs` – SVG input: recognizing, parsing (links to other files refused) and drawing SVGs at any size
- `src/metadata.rs` – color profiles (sRGB detection and conversion) and EXIF (rebuilt with only the fields kept), and adding them to JPEG, WebP and PNG files
- `src/presets.rs` – settings presets: the built-in ones, matching settings to a preset, and the user's own in `presets.json`
- `src/taskbar.rs` – taskbar button progress and flash
- `src/winicon.rs` – sets the window icon, icon-font detection, title bar tint and bringing the window to the front (Win32)
- `src/single_instance.rs` – one window at a time: a named mutex and a named pipe that later copies of the app hand their files to
- `installer/gravingine.iss` – the Inno Setup installer script
- `res/app.manifest` – embedded by `build.rs`: Common Controls v6 (system dialogs) and per-monitor DPI awareness
- `res/gravingine.ico` – the Gravingine logo at 16 to 256 px: the icon of the exe and the installer
- `res/gravingine-logo.png`, `res/gravitide-icon.svg` – the app and Gravitide logos shown in the About dialog; the PNG (the 256 px image of the `.ico`) is also the window icon

The Win32 (native-windows-gui) version of the UI is kept on the `win32-ui` branch.

Debug builds can render their own window to a PNG and exit, which is handy for checking the layout
(snapshot runs never save settings):

```bash
GIO_SNAPSHOT=window.png cargo run -- "D:\Photos"
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_RUN=1 cargo run -- "D:\Photos"   # optimize first, then capture
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_RUN=1 GIO_SNAPSHOT_MIDRUN=300 cargo run -- "D:\Photos"   # capture while optimizing
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_ALL_ON=1 cargo run   # switch every format and resizing on first
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_RESIZE=2 cargo run -- "D:\Photos"   # resizing on, with the 3rd resize choice (Medium)
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_RUN=1 GIO_SNAPSHOT_CLEAR=1 cargo run -- "D:\Photos"   # optimize with "Clear images ... once optimized" on
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_PRESET=0 cargo run -- "D:\Photos"   # apply the first preset (Web)
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_PRESET_DIALOG=1 cargo run   # the "Save as preset" dialog
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_SAVE_PRESET="My blog" cargo run   # save the settings as a preset (not written to disk)
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_TARGET=200 GIO_SNAPSHOT_RUN=1 cargo run -- "D:\Photos"   # target file size on, at 200 KB
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_SCROLL=820 cargo run   # scroll the settings pane down 820 px
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_METADATA=1 GIO_SNAPSHOT_SCROLL=2000 cargo run   # metadata "Keep, except location" (GIO_SNAPSHOT_COLOR=1: Convert to sRGB)
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_SCROLL=2000 GIO_SNAPSHOT_CLICK=225,700 cargo run   # click at (225, 700) logical px first, e.g. to open the Metadata drop-down list
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_INFO=1 cargo run   # a "How it works" dialog (1 target file size, 2 color profile and metadata)
# Snapshot runs leave "Clear images ... once optimized" off unless GIO_SNAPSHOT_CLEAR=1.
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_RUN=1 GIO_SNAPSHOT_COMPARE=0 cargo run -- "D:\Photos"   # run, then open the comparison for the first image
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_RUN=1 GIO_SNAPSHOT_COMPARE=0 GIO_SNAPSHOT_ZOOM=100 GIO_SNAPSHOT_SPLIT=0.3 cargo run -- "D:\Photos"   # ...at 100% (or 25, 50, 75), line at 30%
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_ALL_ON=1 GIO_SNAPSHOT_COMPARE=0 GIO_SNAPSHOT_COMPARE_FORMAT=2 cargo run -- "D:\Photos"   # live preview of the AVIF (3rd format chip)
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_COMPARE=0 cargo run -- "D:\Photos"   # live preview of the first image, nothing optimized
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_COMPARE=0 GIO_SNAPSHOT_RETUNE=20 cargo run -- "D:\Photos"   # ...then set WebP/JPEG quality to 20 while it's open
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_COMPARE=0 GIO_SNAPSHOT_RETUNE=20 GIO_SNAPSHOT_WAIT=2000 cargo run -- "D:\Photos"   # ...capture after 2 s, while the preview is updating
GIO_THEME=dark cargo run   # force dark (or light) instead of following Windows
GIO_SNAPSHOT=window.png GIO_SNAPSHOT_ABOUT=1 cargo run   # the About dialog (GIO_SNAPSHOT_ABOUT=licenses: its Licenses view)
cargo build --release --features snapshot   # the same self-snapshots in an optimized build
```

## License

MIT © 2026 Gravitide Pvt Ltd. See [LICENSE](LICENSE). The app uses open-source components under their own licenses, listed in *About › Licenses*.
