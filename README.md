# VIctory for Radeon RX Vega 64

A Windows build of VIctory configured for testing Grand Theft Auto VI Xbox Series S software on an AMD Radeon RX Vega 64.

This fork is experimental. It is not a ready-to-play release, and the 3D gameplay black screen remains unresolved.

## Test system

| Component | System |
|---|---|
| GPU | AMD Radeon RX Vega 64, 8 GB HBM2 |
| CPU | AMD Ryzen 5 5600X |
| System memory | 32 GB RAM |
| OS | Windows 10, build 19045 |
| GPU features reported by the runtime | D3D12 feature level 12_0, shader model 6.6, minimum wave size 64 |
| Mesh shaders | Compute and vertex emulation |

The values above come from the Vega 64 test machine and its GPU probe. System RAM does not increase the card's 8 GB of video memory.

## Current status (2026-12-04)

**No 3D gameplay frame has been visually confirmed.** The latest hardware capture is from build #39 (commit `2b41ed6`): it rendered the 2D loading artwork, advanced to the “VICE CITY, TWO YEARS AGO” transition, and submitted thousands of draws, but the capture at frame 3395 still shows the title card or black output.

Build #41 completed successfully on GitHub for commit `6b14faf` and produced a Windows artifact. That commit disables blending on integer render targets in mixed MRT pipelines, where D3D12 rejects blending. It has not yet been tested in gameplay, so it is not evidence that the black screen is fixed.

Follow-up commit `cddee094` raises the bounded root-view fallback arena from 64 MiB to 512 MiB (up to 512 one-MiB fallback views per frame). Local diagnostics showed the 64-slot pool exhausting and binding null root views during mesh emulation. This adds up to 448 MiB of host-side buffer capacity and has not yet been built or verified on the Vega 64.

The last hardware run reached 0.2–0.8 fps, with 295–657 ms of GPU work and 604–2,517 ms of host preparation per frame. A bounded run was stopped at 28,711 MiB process commit. Another run ended with device removal (`0x887A0005`) at about 18 GiB. Keep the 28 GiB guard; system RAM does not add to GPU VRAM.

| Area | Status |
|---|---|
| GPU detection | RX Vega adapter; FL 12_0, SM 6.6, wave64 reported |
| Startup and loading art | Visible; full-color 2D artwork renders |
| Gameplay transition | High-draw stage reached; captures still show the title card/black output |
| Visible 3D gameplay | **Not verified** |
| Speed and stability | Extremely slow; prior runs reached the memory guard or device removal |
| D3D12 validation | Disabled in the latest hardware run; earlier debug-layer initialization failed with `0x887A002D` |

A successful build, loading image, draw count, or PNG is not proof that the 3D world renders. Re-test on the Vega 64 and confirm the world in the live window before calling the issue fixed.

## Download a build

Open [GitHub Actions](https://github.com/thetomika005/victory-polaris-vega64/actions/workflows/build-windows.yml), select a successful Windows build, and download the `victory-polaris-windows-x64` artifact. Extract the ZIP while preserving its folders. The diagnostic executable uses the adjacent `D3D12` folder for the Agility SDK runtime and debug layer.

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

Include the complete `vega64-run.log`, especially D3D12 validation errors, command-list failures, shader translation refusals, and device-removal messages. Also report when the screen goes black, whether controls and audio continue, and the adapter, shader model, wave size, Windows version, and RAM.

A colorful loading image does not prove that the 3D world rendered. The 2026-12-02 Vega64 captures and logs are in the local test output, not bundled with the release.

## Build from source

This fork uses the Rust toolchain in `rust-toolchain.toml` and the MSVC C++ build tools on Windows.

```powershell
cargo build --release -p victory --features victory-gpu/diagnostics --locked
cargo build --profile diag -p victory --features diagnostics,victory-gpu/diagnostics --locked
```

GitHub Actions builds package the app-local DirectX Agility SDK runtime with the Windows executables. The latest CI attempt also exposed a Windows test-linker configuration issue; the fix that scopes the SDK export file to `victory.exe` is awaiting CI validation.

## Related reference

[3amriiato/AMRIATO](https://github.com/3amriiato/AMRIATO) is a separate compatibility test fork with GTX 1070 reports; its mesh-shader-oriented Windows test package is not a Vega64 fix.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
