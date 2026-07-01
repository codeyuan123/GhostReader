# GhostReader Implementation Plan

## Project Location
- Project root: `/root/ghost-reader-app/`
- Plan doc: `/root/ghost-reader/PLAN.md`

## Already Done
- ✅ Vue 3 + Vite project initialized (`npm install` done)
- ✅ `pdfjs-dist@4.9.155` installed
- ✅ Tauri CLI v2.11.4 installed (`cargo tauri` available)
- ✅ `src-tauri/Cargo.toml` — dependencies: tauri 2, tauri-plugin-shell 2, serde, serde_json
- ✅ `src-tauri/tauri.conf.json` — transparent window, no decorations, alwaysOnTop, min 8px width
- ✅ `src-tauri/src/main.rs` — Tauri commands: set_window_size, set_window_position, get_screen_size, set_always_on_top, show_window, hide_window
- ✅ `src-tauri/icons/` — 32x32.png, 128x128.png, 128x128@2x.png
- ✅ `src/main.js` — Vue app mount

## What You Need To Build

### 1. `src/App.vue` — Main app component
- Root container: transparent background, no default styling that blocks transparency
- Contains PdfViewer component
- Drag region at top (8px height) for window dragging (since no decorations)
- Global keyboard shortcuts:
  - Ctrl+Shift+H: toggle hide/show (call Tauri hide_window/show_window)
  - Ctrl+O: open file dialog
  - Ctrl+Q: quit app
  - Ctrl+Up/Down: adjust window opacity
- Window opacity state (0.3 to 1.0, default 0.85)
- Edge snap logic: on window move, detect if near screen edge, trigger snap

### 2. `src/components/PdfViewer.vue` — Core PDF viewer
- Uses pdfjs-dist to load and render PDF
- Canvas rendering with transparent background processing
- **Transparency algorithm**: after rendering page to canvas, iterate pixels:
  ```
  for each pixel (r, g, b, a):
    brightness = (r + g + b) / 3
    if brightness > threshold (default 240):
      set alpha = 0  // make background transparent
    else:
      keep original pixel  // preserve text/images
  ```
- Threshold adjustable via slider (range 200-255)
- Page navigation: left/right arrows, mouse wheel
- Zoom: Ctrl+mouse wheel, fit-to-width by default
- Page counter display

### 3. `src/components/Toolbar.vue` — Compact toolbar
- Shows in "full" mode (width > 500px), hides in "compact" mode
- Contains: open file button, page prev/next, page number, zoom controls, opacity slider, threshold slider, always-on-top toggle, snap toggle
- Semi-transparent dark background, small icons
- Auto-hide after 3 seconds of inactivity, show on mouse move to top

### 4. `src/components/SnapBar.vue` — Edge snap indicator
- When window is near screen edge, show snap indicator
- Three states: hidden (8px), compact (320px), full (600px)
- Smooth CSS transition for width changes
- In hidden state: just a thin colored strip, hover to expand
- In compact state: single column layout, overlay page buttons at bottom
- In full state: normal layout with toolbar

### 5. `src/styles.css` — Global styles
- `html, body { background: transparent; }` — CRITICAL for window transparency
- `* { box-sizing: border-box; }`
- Scrollbar styling (thin, semi-transparent)
- Animation keyframes for snap transitions

### 6. `vite.config.js` — Update for Tauri
- Add `server.strictPort: true`
- Add `envPrefix: ["VITE_", "TAURI_"]`
- Add `resolve.alias` for `@` → `src/`

### 7. `index.html` — Update
- Ensure no default white background
- Add `<meta>` for transparency support

## Key Technical Details

### PDF.js Setup
```js
import * as pdfjsLib from 'pdfjs-dist'
pdfjsLib.GlobalWorkerOptions.workerSrc = new URL(
  'pdfjs-dist/build/pdf.worker.mjs',
  import.meta.url
).toString()
```

### Tauri Window Drag
Add `data-tauri-drag-region` attribute to the drag area div.

### Tauri API Calls
```js
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

// Example:
await invoke('set_window_size', { width: 320, height: 800 })
await invoke('hide_window')
await invoke('show_window')
const [screenW, screenH] = await invoke('get_screen_size')
```

### Edge Snap Logic
- On window position change (poll or event), check if window X is within 20px of screen edge
- If near left edge: snap to x=0, set width to current mode (8/320/600)
- If near right edge: snap to x=screenW-width
- Three width modes with smooth transition:
  - HIDDEN: 8px (just a strip)
  - COMPACT: 320px (phone-width reading)
  - FULL: 600px (normal reading)
- Mouse enter on hidden strip → expand to compact
- Double-click top bar → toggle compact/full
- Drag away from edge → restore free mode

### Transparency Processing
- Render PDF page to offscreen canvas
- Get ImageData, process pixels
- Put processed ImageData to visible canvas
- Do this for each page on render
- Cache processed pages for performance

## Important Notes
- The app MUST work on Linux first (current dev machine)
- Window transparency requires compositor support (most modern Linux DEs have this)
- Tauri 2 API: use `@tauri-apps/api` v2 (not v1)
- For file dialog: use `@tauri-apps/plugin-dialog` (need to add to Cargo.toml and install npm package)
- For global shortcuts: use `@tauri-apps/plugin-global-shortcut`
- The Rust main.rs already has basic window commands, you may need to add dialog plugin
