# VectorCraft Android engineering audit

## Repository baseline

Source commit `9a1a158a3fd8dffa7de378a47fea1b825df85e98` from `Everythingmaven/vectorcraft`. Cargo workspace in Rust 2024 edition with Rust 1.95 declared. Code is MIT OR Apache-2.0. Keep the notices and attribution for bundled assets and dependencies with a distributed package. The launcher uses the app’s existing icon under `assets/app-icon`.

VectorcraftApp defines the canvas, menu bar, docked panels and precision tool controls. The desktop eframe host forwards input and app logic, and injects the filesystem, clipboard, display and native-window services.

The command-based engine composes document, tools, path operations, renderer, typography and SVG/PDF import and export. The Android host uses the same engine and caption-free egui application entry.

The existing desktop executable enters through `apps/vectorcraft/src/main.rs`. The Android entry point is `apps/vectorcraft-android/src/lib.rs`. The original desktop manifest and entry point are left intact. The pinned egui/eframe and winit forks include NativeActivity support and wgpu surface lifecycle handling. Android uses a single activity with egui viewports embedded. The initial package targets ARM64 and declares minimum API 28 and target API 36. Those SDK values are initial engineering choices pending device testing.

## Project compatibility and data safety

The native `.vectorcraft` format uses the existing envelope crate. SVG and PDF go through their existing codecs. The first Android host sets the native recovery subsystem’s default folder inside app-private storage. This change leaves the format schema intact. Verify provider copies and interrupted saves against temporary copies of desktop projects before handling originals.

## Build and installation

Use the shared `packaging/android/build-android.sh` in the Everythingmaven SoundCraft fork with the Rust ARM64 Android target, NDK r28c, Android platform 36 and build-tools 36. The installer is applicable when a signed APK has passed the script. Install with `adb -s SERIAL install -r vectorcraft-arm64.apk` and launch VectorCraft from the launcher. This host has a separate application ID of `com.everythingmaven.vectorcraft`.

Existing tests cover SVG round-trips, recovery and engine plug-in export. Verify node edits, guides, text and transforms on-device, then reopen the native document on desktop and compare SVG output.

## Limitations and remaining work

Integrate Storage Access Framework open, save, export and place actions. Wire preferences, fonts and clipboard. Verify in-window floating panels, touch precision, stylus and keyboard shortcuts on a phone and with external input.

The first manifest requests landscape. Portrait panel handling, touch sizing, gestures, external input and DeX still require verification or implementation. The app’s existing layout is the source of the Android workspace. Phone-sized menu and panel reachability require device tests. Startup, GPU, memory, battery and thermal measurements remain pending.

## Verification evidence

- Baseline Cargo dependency resolution passed on the recorded commit.
- ARM64 Android compilation status is **linked**.
- APK build and signing status is **signed and verified (296.4 MiB)**.
- Manifest and launcher resource check status is **passed**.
- Existing Linux library test status is **44 passed, 0 failed**.
- Workspace formatting passed `cargo fmt --all --check`.
- Existing architecture check status is **passed**.
- Linux desktop compilation status is **pending**.
- Android device testing remains pending.
- Logs in the workspace root under `vectorcraft.android-*.log`, `vectorcraft.apk-build.log`, `vectorcraft.format-test.log` and `packaging-test.log`. The Android dependency license inventory is in `vectorcraft.android-licenses.log`.
