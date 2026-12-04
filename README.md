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
The repository also contains `MASTER-CONTEXT.md` notes for an RX 560 XT, Intel i3-12100F, and 16 GB system. Those observations belong to a different machine/repository lineage and are not Vega 64 test evidence; use them only when their hardware and revision are explicitly identified.

## Current status (updated 2026-12-04)

**The 3D black screen remains unresolved; no complete 3D gameplay frame has been visually confirmed.** GitHub Windows build #59 at commit `f63fbd5` ran on the Vega 64 for three minutes without crashing or reporting device removal. The visible game process stayed responsive and reported about 30 fps, 11 draws per frame, and 2.5–2.6 ms GPU time. The run used the existing mesh-emulation and memory settings, including the diagnostic `VICTORY_PRESENT_LAST_TARGET=1` override. The automation could not capture the game image, so these runtime counters do not prove that the 3D world was visible.

Build #59 created 1,573 graphics pipelines and 167 emulated-mesh pipelines, and translated 2,011 shaders. Two graphics PSOs were rejected with `E_INVALIDARG`; the new diagnostic recorded one target format value of 26 and one of 2. The remaining logged blend, rasterizer, depth, topology, and sample fields appear valid, so these two refusals alone do not explain a fully black scene. The shader probe reported wave64 with barycentrics unsupported and no refusal counters. No device-removal or missing-view warning appeared.

The process reached 23,934 MiB private memory and 17,892 MiB working set before the three-minute test limit stopped it. Keep the existing 28 GiB guard. The run log also reported 545 null placed-texture slots; this is a lead for a controlled missing-texture diagnostic, not proof that those slots cause the black screen.

A previous session reported that only character silhouettes appeared in the scene. The exact build, run ID, and capture were not preserved, so this remains a historical user-reported observation and is not attributed to build #59 or treated as proof of a fully rendered 3D world.

An earlier hardware run (#39) rendered the 2D loading artwork and reached the “VICE CITY, TWO YEARS AGO” transition, but the frame-3395 capture still showed the title card or black output. That run measured 0.2–0.8 fps and substantial host preparation time. Loading art, submitted draws, a successful build, and a PNG do not prove that the 3D world rendered.

| Area | Status |
|---|---|
| GPU detection | RX Vega adapter; FL 12_0, SM 6.6 and wave64 reported |
| Startup and loading art | Visible; full-color 2D artwork renders |
| Gameplay process | Build #59 stayed responsive for 3 minutes at about 30 fps and 11 draws/frame |
| Pipeline diagnostics | 1,573 graphics and 167 emulated-mesh pipelines created; 2 graphics PSOs refused with `E_INVALIDARG` |
| Historical partial rendering | A prior session reported silhouettes only; build/run provenance is unavailable |
| Visible 3D gameplay | **Not verified** |
| Latest Windows build | #59 passed at `f63fbd5`; release tag `vega64-agility-59` |
| Stability and memory | No crash or device removal in this run; peak process private memory was 23,934 MiB, below the unchanged 28 GiB guard |
| Diagnostic limitations | The desktop capture API could not capture the game window. The run used `VICTORY_PRESENT_LAST_TARGET=1`, so it is a diagnostic configuration |

Only call this fixed after a live Vega 64 run visibly renders the 3D world and remains stable. The RX 560 XT notes in `MASTER-CONTEXT.md` must not be presented as Vega 64 validation.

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

The GitHub Actions workflow packages the app-local DirectX Agility SDK runtime with the Windows executables. Windows build #56 passed on `24c5f414`. The separate CI check failed: Clippy reported 23 denied warnings in other modules, and the repository policy test rejected `apps/victory/victory-agility.def`. The current build has not been run on the Vega 64; a successful Actions build is not gameplay validation.

## Related reference

[3amriiato/AMRIATO](https://github.com/3amriiato/AMRIATO) is a separate compatibility test fork with GTX 1070 reports; its mesh-shader-oriented Windows test package is not a Vega64 fix.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
