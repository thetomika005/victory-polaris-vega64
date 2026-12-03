# VIctory for Radeon RX Vega 64

A Windows build of VIctory configured for testing Grand Theft Auto VI Xbox Series S software on an AMD Radeon RX Vega 64.

This fork is experimental. It is not a ready-to-play release, and the current Vega 64 test still has a black gameplay screen.

## Test system

| Component | System |
|---|---|
| GPU | AMD Radeon RX Vega 64, 8 GB HBM2 |
| CPU | AMD Ryzen 5 5600X |
| System memory | 32 GB RAM |
| OS | Windows 10, build 19045 |
| GPU features reported by the runtime | D3D12 feature level 12_0, shader model 6.6, minimum wave size 64 |
| Mesh shaders | Compute and vertex emulation |

The values above come from the Vega 64 test machine and its GPU probe. System RAM does not increase the card’s 8 GB of video memory.

## Current status (tested 2026-12-03)

**The 3D gameplay black screen and crash are unresolved.** The RX Vega 64 is
detected, and the visible run rendered the title/loading artwork in full color.
After the artwork advanced, the window went black while VIctory continued at
about 27–30 fps. No 3D world has been visually confirmed.

The latest run ended after a D3D12 submission with `0x887A0001` (invalid call).
The report covered one command list with 4,391 recorded operations. Its last
six notes were dropped dispatches for compute shader
`e30970f1727063fd`, but later pipeline refusals report `0x887A0005` (device
already removed), so those dropped dispatches are not established as the cause.
The D3D12 debug layer failed to initialize with `0x887A002D`, and DRED returned
no breadcrumbs; the first invalid command is therefore still unknown.
Microsoft's D3D12 Agility SDK guidance requires the Windows **Graphics Tools**
optional feature as well as the matching SDK debug-layer DLL. This test machine
does not currently allow the capability query without elevation, so that
prerequisite has not yet been verified or installed.

Earlier runs also showed a command-list `Close` failure (`0x80004005`) and high
memory use: one run reached 31 GB of process commit at frame 1777 and was
stopped before system memory was exhausted. A later corrected configuration
still produced a black frame. Treat all Vega64 gameplay results as experimental
until a live 3D scene is visible and the run stays stable.

| Area | Status |
|---|---|
| GPU detection | RX Vega adapter; FL 12_0, SM 6.6 and wave64 reported |
| Startup and loading art | Visible; full-color 2D artwork renders |
| Gameplay transition | Artwork advances, then the window turns black |
| Visible 3D gameplay | **Not verified** |
| Stability | Latest run ended with device removal (`0x887A0001`); earlier `Close` failure also observed |
| Memory | Earlier run reached 31 GB process commit; latest run ended before a comparable late-run measurement |
| D3D12 debug layer / DRED | Debug layer unavailable (`0x887A002D`); no breadcrumbs returned |

## Download a build

Open [GitHub Actions](https://github.com/thetomika005/victory-polaris-vega64/actions/workflows/build-windows.yml), select the latest successful Windows build, and download the `victory-polaris-windows-x64` artifact. Extract the ZIP while preserving its folders. The diagnostic build uses the adjacent `D3D12` folder for the Agility SDK runtime and debug layer.

## Run a GPU check

From PowerShell in the extracted artifact folder:

```powershell
.\target\diag\victory.exe gpu-info
```

Check that the adapter is Radeon RX Vega, shader model 6.6 is available, and the minimum wave size is 64.

## Run the game with diagnostics

Use your own game files. This project does not include the game or its assets.

```powershell
$game = 'D:\path\to\game_scarlett_master.exe'
$env:VICTORY_MESH_EMULATION = '1'
$env:VICTORY_PIPELINE_BUDGET_MS = '8000'
$env:VICTORY_D3D12_DEBUG = '1'
$env:VICTORY_D3D12_DRED = '1'
$env:VICTORY_LOG = 'info'
.\target\diag\victory.exe run $game --console series-s --execute 2>&1 |
  Tee-Object -FilePath .\vega64-run.log
```

Keep `victory.exe` beside its `D3D12` folder. Use a fresh log for each run. On Windows 10, install the **Graphics Tools** optional feature before expecting `VICTORY_D3D12_DEBUG=1` to validate calls; the diagnostic build also needs the matching `D3D12SDKLayers.dll` beside `D3D12Core.dll`. Without those components, the run continues without validation and reports `0x887A002D`. `VICTORY_PIPELINE_BUDGET_MS` raises the per-frame wait for first-use host pipelines; 8 seconds is the Vega mesh-emulation diagnostic setting, to avoid dropping a world pass while its pipeline is still compiling. D3D12 validation can slow the game substantially; disable `VICTORY_D3D12_DEBUG` for ordinary performance checks.

## Help diagnose a black screen

Include the following when sharing a run:

- The complete `vega64-run.log`, especially D3D12 validation errors, command-list failures, shader translation refusals, and device-removal messages.
- Whether the screen is black at startup, during loading, or only after gameplay begins.
- Whether controls and game audio continue while the screen is black.
- The reported adapter, shader model, minimum wave size, Windows version, and RAM.

A colorful loading image does not prove that the 3D world rendered. Confirm gameplay visually in the live window and check that world frames contain substantial draw activity before calling the issue fixed. The 2026-12-02 Vega64 captures and logs are in the local test output, not bundled with the release.

## Build from source

This fork uses the Rust toolchain in `rust-toolchain.toml` and the MSVC C++ build tools on Windows.

```powershell
cargo build --release -p victory --features victory-gpu/diagnostics --locked
cargo build --profile diag -p victory --features diagnostics,victory-gpu/diagnostics --locked
```

The GitHub Actions workflow packages the app-local DirectX Agility SDK runtime with the Windows executables. On the test host, the debug layer still failed to initialize (`0x887A002D`), so the latest run did not get GPU-based D3D12 validation.

## Related reference

[3amriiato/AMRIATO](https://github.com/3amriiato/AMRIATO) is a separate compatibility test fork with GTX 1070 reports; its mesh-shader-oriented Windows test package is not a Vega64 fix.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
