# Nyxstudio in an Android browser

This is the existing Rust/WebAssembly editor, not a separate JavaScript demo or a native Android APK. Its touch UI, document model, renderer and editing tools share the desktop editor's code. Android support depends on the browser, GPU driver, available memory and the size of the place you open.

## Open the editor

Use an up-to-date standalone Chrome browser on Android. In-app browsers may run an older Android System WebView and lack WebAssembly features required by Luau. Open the deployed editor's HTTPS address; do not open `web/index.html` directly from the phone's file manager, because it must first be built into a WebAssembly application.

The startup check tests WebAssembly SIMD, standard WebAssembly exception handling (`try_table`), and graphics API availability. A WebGPU API being present does not prove that a usable GPU adapter exists; the editor checks that when it starts. WebGL2 remains the default on Android when available, preserving the project's existing workaround for mobile WebGPU shader-compilation stalls. No experimental Chrome flags are required. Existing `?webgpu=1` and `?webgl=1` overrides remain available for diagnostics.

Start with a small baseplate and save/export regularly. Large places can exceed a phone's graphics or memory budget. Landscape gives the viewport and panels more room, but portrait remains usable. The editor already has its own mobile toolbar, panels and touch navigation; these are not replaced by HTML buttons.

## Touch controls

The existing mobile interface provides tools and panel drawers, a fly joystick with altitude controls, one-finger camera look, two-finger pan/pinch, selection and transform gizmos. Long-press context actions now remain eligible while a finger is stationary; small touch jitter does not begin camera rotation until the existing egui click-slop threshold is crossed. Once a camera drag begins, moving back toward its starting point does not turn it into a long-press.

Oversized toolbars scroll along their main axis, so swipe across a horizontal bar or along a vertical bar to reach later actions. Their bounds respect existing cutout padding and tablet drawer reservations. Hiding the ViewCube also removes its invisible input exclusion area. Desktop visibility and input paths are preserved.

## Keyboard, rotation and cutouts

The web canvas follows `window.visualViewport` on mobile. This is important on Android because the on-screen keyboard can shrink the visible area without shrinking the layout viewport. Rotation, browser toolbar changes, keyboard dismissal and viewport panning trigger a resize. Display-cutout padding remains handled by the editor's existing safe-area inset bridge.

The shell requests `interactive-widget=resizes-content` where supported, with `visualViewport` sizing as the fallback. On browsers without that API it falls back to the normal window/document dimensions. Desktop canvas sizing and mouse/keyboard controls are unchanged.

## Build and serve

The complete editor needs Rust, the `wasm32-unknown-unknown` target, Trunk, and WASI SDK 34 for the vendored Luau C++ VM. Use the SDK archive matching your computer architecture. The release packaging script additionally needs Brotli and gzip.

```sh
rustup target add wasm32-unknown-unknown
# Install Trunk and WASI SDK 34; set the SDK location:
export WASI_SDK_PATH="$HOME/.local/wasi-sdk"
trunk build --release
HOSTS=0.0.0.0 PORT=8088 node scripts/serve-web.mjs
```

For a local-network test, open `http://<computer-LAN-IP>:8088` from the Android phone on the same trusted Wi-Fi network. HTTP may use WebGL2, but WebGPU and some clipboard/share capabilities require HTTPS. Use HTTPS for a public deployment. Do not expose the development server or diagnostic endpoints to an untrusted network without reviewing the existing proxy/relay security configuration.

The existing server also supports Roblox asset/API proxy and relay routes. Static-only hosting can run local editing but does not magically provide those backend integrations. Missing optional Studio packs fall back to the project's existing CDN loading path; their network availability is a separate concern from Android layout.

## Automated checks and real-device verification

```sh
node --check web/mobile-compat.js
node --test scripts/mobile-compat.test.mjs
python3 tools/web/check-wasm-panics.py
WASI_SDK_PATH="$HOME/.local/wasi-sdk" cargo check -p rustudio-web --target wasm32-unknown-unknown --locked
```

The Node tests simulate viewport dimensions and graphics availability, and validate tiny feature-probe modules with Node's real WebAssembly engine. They are **not Android browser tests**, GPU rendering tests, or proof of real-device compatibility. GitHub Actions runs these shell regression tests independently of the existing WASM check.

Five Rust regression tests in `src/mobile_ui.rs::mobile_input_tests` cover touch slop/hold state and toolbar placement geometry. On a computer with the native editor's development dependencies installed, run `cargo test --lib mobile_input_tests`. A successful WASM `cargo check` verifies production Rust types but does not execute those tests.

Before claiming a particular phone works, verify the built editor on that device: open a baseplate, select and transform a part using touch only, navigate the camera, open panels in portrait and landscape, edit a script with the Android keyboard, dismiss the keyboard with Back, rotate the phone, save/export and reopen a place, and try Play/Stop on a small scene. Also verify a desktop browser still supports its existing mouse and keyboard workflow. Record device, Android version, browser version, result and any GPU/memory failures. No physical Android device result is implied by the automated tests.
