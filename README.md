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

**The 3D black screen remains unresolved; no gameplay frame has been confirmed.** Two runs used Windows GitHub Actions build #59 on the Vega 64:

- The release run stayed at the “PLAYER A” account picker. It did not receive controller input, so it is not gameplay evidence.
- The diagnostic executable received a scripted emulated A press (`VICTORY_KEYS=45:Enter`). The capture advanced from the picker at frame 1,024 to full-color loading artwork at frame 2,048. It did not capture 3D gameplay. A visible loading image confirms the input advanced the game, not that the world rendered.

A separate run of that diagnostic executable enabled D3D12 GPU-based validation. It emitted 1,361 resource validation warnings before the unchanged memory guard stopped the run at 31,090 MiB process private memory. The largest groups were SRV dimension mismatches: shaders expecting structured buffers with raw descriptors (910 reports) and shaders expecting raw buffers with structured descriptors (438 reports). There were also SRV/UAV format channel-class mismatches. These are concrete descriptor/shader-interface defects to investigate, but the log does not establish that any single warning caused the black screen or a device removal. The validation run ended by the memory guard; it did not confirm gameplay or a fix.

The diagnostic run showed steep memory growth: private memory rose from 3,916 MiB to 31,090 MiB in about 2 minutes 16 seconds. Keep the existing memory guard. Do not raise memory budgets based on this run.

A previous session reported that only character silhouettes appeared in a scene. The exact build, run ID, and capture were not preserved, so this remains a historical user-reported observation and is not attributed to build #59 or treated as proof of a fully rendered 3D world.

Earlier Vega 64 runs also reached loading artwork and the “VICE CITY, TWO YEARS AGO” transition, but their captures showed the title card or black output. Those runs measured 0.2–0.8 fps and substantial host preparation time. Loading art, submitted draws, a successful build, and a PNG do not prove that the 3D world rendered.

| Area | Status |
|---|---|
| GPU detection | RX Vega adapter; FL 12_0, SM 6.6 and wave64 reported |
| Startup and picker | The near-black account picker is visible in captured present frames |
| Emulated controller input | Scripted A press advanced from the picker to loading artwork |
| Gameplay | **3D gameplay not visually confirmed** |
| GPU validation | 1,361 descriptor/resource warnings; main groups are SRV dimension mismatches |
| Historical partial rendering | A prior session reported silhouettes only; build/run provenance is unavailable |
| Stability and memory | Validation run stopped by the memory guard at 31,090 MiB private memory |
| Visible 3D gameplay | **Not verified** |

The next investigation should trace the logged raw/structured SRV mismatches from translated shader resource expectations to the matching host descriptor slots. Treat them as leads, not as a proven black-screen cause. Do not increase memory budgets or change several variables in one experiment.

Only call this fixed after a live Vega 64 run visibly renders the 3D world and remains stable. The RX 560 XT notes in `MASTER-CONTEXT.md` must not be presented as Vega 64 validation.

## Download a build

Open [GitHub Actions](https://github.com/thetomika005/victory-polaris-vega64/actions/workflows/build-windows.yml), select the latest successful Windows build, and download the `victory-polaris-windows-x64` artifact. Extract the ZIP while preserving its folders. The diagnostic build uses the adjacent `D3D12` folder for the Agility SDK runtime and debug layer.

## Run a GPU check

From PowerShell in the extracted artifact folder:

```powershell
.\target\diag\victory.exe gpu-info
```

Check that the adapter is Radeon RX Vega, shader model 6.6 is available, and the minimum wave size is 64.

## Vega 64 mesh-barrier A/B experiment

The experimental branch `vega64/first-pass-gpu-audit` tests the emulated-mesh
submission path with the extra device-wide UAV barrier disabled by default.
The output buffer still receives its resource-specific UAV-to-SRV transition.
This is a performance experiment, not a confirmed improvement; a driver may
need the wider barrier for correctness.

To compare the two paths, use the same scene and build:

- **A — transition only:** leave `VICTORY_MESH_UAV_BARRIER` unset.
- **B — compatibility barrier:** set `$env:VICTORY_MESH_UAV_BARRIER = '1'`
  before launching.

Compare stable frame-time averages, not a single FPS reading. If B produces
rendering corruption or A does not render correctly, stop the test and restore
the compatibility path. This switch applies only to binaries built from this
repository branch; it does not change Simo's Old Wolf / RX580 executable.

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

The GitHub Actions workflow packages the app-local DirectX Agility SDK runtime with the Windows executables. Windows build #59 passed on commit `f63fbd5` and ran on the Vega 64. The separate CI check failed: Clippy reported 23 denied warnings in other modules, and the repository policy test rejected `apps/victory/victory-agility.def`. The successful build and loading-art capture are not gameplay validation.

## Related reference

[3amriiato/AMRIATO](https://github.com/3amriiato/AMRIATO) is a separate compatibility test fork with GTX 1070 reports; its mesh-shader-oriented Windows test package is not a Vega64 fix.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
