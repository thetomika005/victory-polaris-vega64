use anyhow::{Context, Result};

pub fn run() -> Result<()> {
    #[cfg(windows)]
    {
        let host = victory_shader::emit::host::Host::new(false)
            .map_err(anyhow::Error::msg)
            .context("creating a D3D12 feature-level 12_0 device")?;
        let info = host.info();
        let major = info.shader_model >> 4;
        let minor = info.shader_model & 0x0f;
        println!("Adapter: {}", info.adapter);
        println!("D3D12 feature level: 12_0 or newer");
        println!("Shader model: {major}.{minor} (6.6 required)");
        println!(
            "Mesh shaders: {}",
            if info.mesh_shaders {
                "native"
            } else {
                "compute + vertex emulation"
            }
        );
        match info.wave_lane_count_min {
            Some(min) => println!("Minimum wave lanes: {min}"),
            None => println!("Minimum wave lanes: query unavailable"),
        }
        if info.shader_model < 0x66 {
            anyhow::bail!("this adapter does not meet the SM 6.6 requirement");
        }
        Ok(())
    }
    #[cfg(not(windows))]
    anyhow::bail!("GPU information is available only on Windows")
}
