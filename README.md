# AdigunElectPlan

[Open Studio](https://adigunelectplan.hephzibahbehulah.com/#studio) · [Product home](https://adigunelectplan.hephzibahbehulah.com/) · [Engineering status](PROJECT_STATUS.md)

AdigunElectPlan is Hephzibah Behulah’s standalone electrical CAD and engineering workspace. It includes a schematic editor, component catalogues, example projects and 3D panel layout. The application, assets and build scripts live in this repository.

## First drawing

1. Open Studio. In File → Start, choose the conveyor example or create your own project.
2. Open Insert, choose a symbol and click on the drawing. Press Escape to finish placing it. Select the symbol and use its properties to make changes.
3. Switch between Pages, Devices and Connections using the left strip. Select the current icon again to close its panel. Canvas panels controls the visibility of the floating bars. Scroll a narrow tool or status strip horizontally to reach the remaining controls.
4. Save with Ctrl+S. Confirm the downloaded `.oec` file is on your computer. Reopen it from File or drop it onto the editor. Keep a second copy before clearing site data or changing browser profiles.

## Install and reopen

Open Studio online in Chrome. Choose the install icon or **Install page as app** from Chrome’s menu. Launch AdigunElectPlan from your applications list. The standalone app opens Studio. If an older shortcut fails, open the Studio link above online and reinstall the application without clearing its site data.

The first online launch needs time to download the editor and prepare offline storage. Before disconnecting, close the app and reopen it once to check the installation. Offline use covers the editor and packaged resources. Videos and external services need a connection. Browser storage limits, cleanup or eviction can require an online launch again. If loading fails, reconnect and use the retry button.

## Shared devices and recovery

**Resume browser workspace** lets the native editor restore its local state according to the startup settings. **Start temporary session** skips the saved drawing and its autosave store. Download temporary work before closing. Temporary sessions leave the previous browser workspace in place.

Anyone using the same browser profile can choose Resume. Downloads remain on the device. Use separate browser or operating system profiles for different people. This release offers no hosted sign-in, cloud backup or verified account separation. Choosing temporary mode is not a privacy boundary. Do not rely on browser recovery as your only backup.

## Owner handoff

- The production branch is `main`. See [the publishing workflow](.github/workflows/publish.yml) and [the native candidate workflow](.github/workflows/studio-preview.yml). Build a native preview from the exact source first. The review links the preview run, artifact and file digests in [the candidate record](development/native-studio-candidate.json). Rust workspace tests and native and WebAssembly Clippy checks must pass before publishing.
- To package a verified preview locally, point `ELECTPLAN_NATIVE_DIR` at its extracted `studio` directory and run `python3 scripts/adigun/build_site.py`. Serve `dist` with `python3 -m http.server 4573 --directory dist --bind 127.0.0.1`. Serve only the packaged directory. Never put project downloads, credentials or private configuration in it.
- Run the Playwright checks under [tests/adigun](tests/adigun). With Chromium and Playwright installed, run `node tests/adigun/installed.cjs http://127.0.0.1:4573/` for installation, then run `startup.cjs`, `guest-recovery.cjs`, `edge-panels.cjs` and `component-roundtrip.cjs` the same way. Use an isolated browser profile and the included example. Confirm the published revision and file hashes with `python3 scripts/adigun/verify_live.py` from the exact deployed checkout.
- The [status log](PROJECT_STATUS.md) tracks verified work and open limitations. Four language controls are available. Some specialist translations remain incomplete. Verify ratings, clearances and compliance with qualified professionals before manufacturing or energizing any assembly.

## Origin and licences

The native editor comes from [nilres/OpenECraft](https://github.com/nilres/OpenECraft), pinned in [UPSTREAM.json](UPSTREAM.json). The original MIT or Apache-2.0 licences, third-party notices and [upstream documentation](docs/upstream/README.md) remain available. Technical identifiers and project formats are preserved for compatibility.
