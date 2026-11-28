use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|dir| dir.join("middle_korean_wasm/Cargo.toml").is_file())
        .ok_or("project root not found")?;
    let pkg = root.join("middle_korean_web/www/pkg");

    let wasm_pack = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".cargo")))
        .map(|cargo| cargo.join("bin").join(format!("wasm-pack{}", env::consts::EXE_SUFFIX)))
        .filter(|path| path.exists())
        .unwrap_or("wasm-pack".into());
    let status = Command::new(wasm_pack)
        .arg("build")
        .arg(root.join("middle_korean_wasm"))
        .args(["--target", "no-modules", "--no-typescript", "--no-pack", "--out-dir"])
        .arg(&pkg)
        .status()
        .map_err(|e| format!("wasm-pack not found ({e}), run `cargo install wasm-pack`"))?;
    if !status.success() {
        return Err("wasm-pack failed".into());
    }

    let js = fs::read_to_string(pkg.join("middle_korean_wasm.js"))?;
    let wasm = base64(&fs::read(pkg.join("middle_korean_wasm_bg.wasm"))?);
    fs::write(
        pkg.join("bundle.js"),
        format!("{js}\nwasm_bindgen.initSync({{ module: Uint8Array.from(atob(\"{wasm}\"), (c) => c.charCodeAt(0)) }});\n"),
    )?;
    Ok(())
}

fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    data.chunks(3)
        .flat_map(|chunk| {
            let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - i * 8));
            (0..4).map(move |i| match i <= chunk.len() {
                true => TABLE[(n >> (18 - i * 6) & 0x3f) as usize] as char,
                false => '=',
            })
        })
        .collect()
}
