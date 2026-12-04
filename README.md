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

**The 3D black screen remains unresolved; no complete 3D gameplay frame has been visually confirmed.** The latest visible Vega 64 hardware run is still build #52 at commit `b0dac5d`: it rendered full-color loading artwork, then turned black at about 29 fps with 3 draws per frame. The process exited after D3D12 reported an invalid call/device removal (`0x887A0001`); the DRED report had no breadcrumbs. Private commit reached about 24.9 GiB, below the unchanged 28 GiB guard. Builds #55 and #56 add exact GFX10 instruction text to shader refusal diagnostics and always bind fallback view/sampler heaps before directly indexed root signatures. The Windows build #56 passed on GitHub, but it has not yet been run on the Vega 64, so these changes are not hardware-validated.

A previous session reported that only character silhouettes appeared in the scene. The exact build, run ID, and capture were not preserved, so this is recorded as a historical user-reported observation and is not attributed to build #52 or treated as proof of a fully rendered 3D world.

An earlier hardware run (#39) rendered the 2D loading artwork and reached the “VICE CITY, TWO YEARS AGO” transition, but the frame-3395 capture still showed the title card or black output. That run measured 0.2–0.8 fps and substantial host preparation time. Loading art, submitted draws, a successful build, and a PNG do not prove that the 3D world rendered.

| Area | Status |
|---|---|
| GPU detection | RX Vega adapter; FL 12_0, SM 6.6 and wave64 reported |
| Startup and loading art | Visible; full-color 2D artwork renders |
| Gameplay | Latest visible run turned black after loading art and exited after D3D12 invalid-call/device-removal (`0x887A0001`) |
| Historical partial rendering | A prior session reported silhouettes only; build/run provenance is unavailable |
| Visible 3D gameplay | **Not verified** |
| Latest Windows build | #56 passed at `24c5f414`; no Vega 64 run of this build is recorded |
| Current code change | Bind both fallback heaps before directly indexed root signatures; add native instruction text to translation refusals. Hardware effect is unverified |
| Stability and memory | Latest run exited below the 28 GiB process-commit guard; keep the existing guard |
| D3D12 validation | Enabled for this run; DRED produced no breadcrumbs. Earlier debug-layer initialization also failed with `0x887A002D` on another run |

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
