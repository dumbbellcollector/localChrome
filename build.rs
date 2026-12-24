// The app logo the window draws at run time, also rendered here as the exe's file icon.
#[allow(dead_code)]
#[path = "src/theme.rs"]
mod theme;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/theme.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        return mingw();
    }
    // Common Controls v6 so the hosted shell views get current visual styles.
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'");
    // link.exe takes a compiled .res directly, so no rc.exe or resource crate is needed.
    let res = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.res");
    std::fs::write(&res, icon_res(&theme::THEMES[0])).unwrap();
    println!("cargo:rustc-link-arg-bins={}", res.display());
}

/// The same manifest and icon for a MinGW build (testing on Linux), where windres makes the object file.
fn mingw() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("localChrome.ico"), theme::THEMES[0].ico()).unwrap();
    std::fs::write(
        out.join("localChrome.manifest"),
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><dependency><dependentAssembly>
<assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
</dependentAssembly></dependency></assembly>"#,
    )
    .unwrap();
    std::fs::write(out.join("localChrome.rc"), "1 ICON \"localChrome.ico\"\n1 24 \"localChrome.manifest\"\n1 16 \"version.bin\"\n").unwrap();
    std::fs::write(out.join("version.bin"), version_info()).unwrap();
    let ok = std::process::Command::new("x86_64-w64-mingw32-windres")
        .current_dir(&out)
        .args(["localChrome.rc", "localChrome-res.o"])
        .status()
        .is_ok_and(|s| s.success());
    assert!(ok, "windres failed");
    println!("cargo:rustc-link-arg-bins={}", out.join("localChrome-res.o").display());
}

/// The version details Windows shows under a file's Properties, as RT_VERSION data.
fn version_info() -> Vec<u8> {
    // length, value length, type (1 = text), key, then value and children, each on a 4-byte boundary
    fn node(kind: u16, key: &str, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
        let mut out = vec![0; 4];
        out.extend(kind.to_le_bytes());
        out.extend(key.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend(value);
        for c in children {
            out.resize(out.len().next_multiple_of(4), 0);
            out.extend(c);
        }
        let n = if kind == 1 { value.len() / 2 } else { value.len() };
        out[2..4].copy_from_slice(&(n as u16).to_le_bytes());
        let len = out.len() as u16;
        out[..2].copy_from_slice(&len.to_le_bytes());
        out
    }
    let version = env!("CARGO_PKG_VERSION");
    let v: Vec<u32> = version.split('.').map(|p| p.parse().unwrap()).collect();
    let (hi, lo) = (v[0] << 16 | v[1], v[2] << 16);
    // VS_FIXEDFILEINFO: file and product version, for Windows NT, an application
    let fixed: Vec<u8> = [0xFEEF04BD, 0x10000, hi, lo, hi, lo, 0x3F, 0, 0x40004, 1, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    let text: Vec<_> = [
        ("FileDescription", "localChrome file explorer"),
        ("FileVersion", version),
        ("InternalName", "localChrome"),
        ("LegalCopyright", "MIT License. Based on explite, Copyright (c) 2026 Logoib"),
        ("OriginalFilename", "localChrome.exe"),
        ("ProductName", "localChrome"),
        ("ProductVersion", version),
    ]
    .iter()
    .map(|(k, v)| node(1, k, &v.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<_>>(), &[]))
    .collect();
    let strings = node(1, "StringFileInfo", &[], &[node(1, "040904B0", &[], &text)]);
    let langs = node(1, "VarFileInfo", &[], &[node(0, "Translation", &0x04B0_0409u32.to_le_bytes(), &[])]);
    node(0, "VS_VERSION_INFO", &fixed, &[strings, langs])
}

/// A .res file: the empty lead entry, one RT_ICON per size, then the RT_GROUP_ICON listing them as icon 1,
/// and the version details.
fn icon_res(t: &theme::Theme) -> Vec<u8> {
    fn entry(out: &mut Vec<u8>, kind: u16, id: u16, flags: u16, data: &[u8]) {
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(32u32.to_le_bytes()); // header size
        for v in [0xFFFF, kind, 0xFFFF, id] {
            out.extend(v.to_le_bytes());
        }
        out.extend(0u32.to_le_bytes()); // data version
        out.extend(flags.to_le_bytes());
        out.extend(if data.is_empty() { 0u16 } else { 0x0409 }.to_le_bytes());
        out.extend([0u8; 8]); // version, characteristics
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let mut out = Vec::new();
    entry(&mut out, 0, 0, 0, &[]);
    let sizes = theme::ICON_SIZES;
    let mut group = Vec::new();
    for v in [0u16, 1, sizes.len() as u16] {
        group.extend(v.to_le_bytes());
    }
    for (i, &n) in sizes.iter().enumerate() {
        let img = theme::dib(&t.logo(n), n);
        entry(&mut out, 3, i as u16 + 1, 0x1010, &img);
        group.extend([n as u8, n as u8, 0, 0]); // 256 is written as 0
        group.extend(1u16.to_le_bytes());
        group.extend(32u16.to_le_bytes());
        group.extend((img.len() as u32).to_le_bytes());
        group.extend((i as u16 + 1).to_le_bytes());
    }
    entry(&mut out, 14, 1, 0x1030, &group);
    entry(&mut out, 16, 1, 0x30, &version_info());
    out
}
