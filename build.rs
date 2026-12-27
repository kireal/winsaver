#[cfg(windows)]
#[path = "assets/icon.rs"]
mod icon;

#[cfg(windows)]
fn main() {
    use std::{env, fs, path::PathBuf, slice};
    use windows::{Win32::Graphics::Direct3D::Fxc::*, core::s};

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let src = include_bytes!("assets/strokes.hlsl");
    for (entry, profile, filename) in [
        (s!("vs"), s!("vs_4_0"), "strokes.vs"),
        (s!("ps"), s!("ps_4_0"), "strokes.ps"),
    ] {
        let mut code = None;
        let mut errors = None;
        // Compile at build time so starting the saver never loads a shader compiler.
        unsafe {
            let result = D3DCompile(
                src.as_ptr().cast(),
                src.len(),
                s!("strokes.hlsl"),
                None,
                None,
                entry,
                profile,
                D3DCOMPILE_OPTIMIZATION_LEVEL3 | D3DCOMPILE_ENABLE_STRICTNESS,
                0,
                &mut code,
                Some(&mut errors),
            );
            if let Some(messages) = errors {
                let bytes = slice::from_raw_parts(
                    messages.GetBufferPointer().cast::<u8>(),
                    messages.GetBufferSize(),
                );
                eprintln!("{}", String::from_utf8_lossy(bytes));
            }
            result.expect("compiling shader");
            let code = code.unwrap();
            fs::write(
                out.join(filename),
                slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize()),
            )
            .unwrap();
        }
    }
    let icon = out.join("nocturne.ico");
    icon::write(&icon).expect("rendering icon");
    winresource::WindowsResource::new()
        .set_icon_with_id(icon.to_str().unwrap(), "101")
        .set("ProductName", "Nocturne")
        .set("FileDescription", "Nocturne")
        .set("OriginalFilename", "Nocturne.scr")
        .set_manifest_file("assets/nocturne.manifest")
        .append_rc_content("STRINGTABLE\nBEGIN\n 1 \"Nocturne\"\nEND\n")
        .compile()
        .expect("compiling Windows resources");
}

#[cfg(not(windows))]
fn main() {}
