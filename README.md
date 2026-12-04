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

**The 3D black screen is unresolved; no 3D gameplay frame has been visually confirmed.** The latest known gameplay diagnostic (run #50) reached the black scene after the loading artwork, then exited with D3D12 device removal (`0x887A0005`, `DXGI_ERROR_DEVICE_REMOVED`). Its final interval reported only one draw per frame. Process commit was about 25 GiB when the run was stopped under the existing memory guard. Do not raise the guard or increase fallback memory budgets based on this run.

The latest previously completed GitHub Windows build was #51 at commit `bf1c227`; it passed compilation and packaging. CI run #36 for that revision failed. Neither result tests gameplay. This fork now includes commit `b0dac5d` (`Restore graphics state after depth copies`): when a depth-copy operation uses a compute pipeline, it rebinds descriptor heaps and restores the active graphics root signature and pipeline state before drawing again. This is a focused hypothesis from source/D3D12 diagnostics, **not a confirmed fix**. It still needs a GitHub build and a visible Vega 64 gameplay test.

An earlier hardware run (#39) rendered the 2D loading artwork and reached the “VICE CITY, TWO YEARS AGO” transition, but the frame-3395 capture still showed the title card or black output. That run measured 0.2–0.8 fps and substantial host preparation time. Loading art, submitted draws, a successful build, and a PNG do not prove that the 3D world rendered.

| Area | Status |
|---|---|
| GPU detection | RX Vega adapter; FL 12_0, SM 6.6 and wave64 reported |
| Startup and loading art | Visible; full-color 2D artwork renders |
| Gameplay | Black output in the latest observed run; device removal followed |
| Visible 3D gameplay | **Not verified** |
| Latest Windows build | #51 passed at `bf1c227`; it predates `b0dac5d` |
| Current code hypothesis | `b0dac5d` restores graphics heaps/root signature/PSO after depth-copy compute work; not yet built or hardware-tested |
| Stability and memory | Earlier guarded runs approached 28 GiB process commit; keep the existing guard |
| D3D12 validation | Disabled in the latest hardware run; earlier debug-layer initialization failed with `0x887A002D` |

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

The GitHub Actions workflow packages the app-local DirectX Agility SDK runtime with the Windows executables. The latest previously completed Windows build was #51 at `bf1c227`; it predates the current source patch `b0dac5d`. A successful Actions build is not gameplay validation.

## Related reference

[3amriiato/AMRIATO](https://github.com/3amriiato/AMRIATO) is a separate compatibility test fork with GTX 1070 reports; its mesh-shader-oriented Windows test package is not a Vega64 fix.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
