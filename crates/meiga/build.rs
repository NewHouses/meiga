//! Embeds in `meiga.exe` its manifest (`meiga.exe.manifest`), its icon
//! (`assets/icon/meiga.ico`), and its name and version, which Windows shows
//! in the Task Manager and in the properties of the file.

use std::error::Error;
use std::path::Path;
use std::{env, fs};

const MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "\\meiga.exe.manifest");
const ICON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "\\..\\..\\assets\\icon\\meiga.ico"
);
const COPYRIGHT: &str = "Copyright (c) 2026 Serxio Simons Casasnovas. All rights reserved.";

/// The types of the resources (`RT_ICON`, `RT_GROUP_ICON` and `RT_VERSION`).
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=meiga.exe.manifest");
    println!("cargo::rerun-if-changed={ICON}");

    // The options below belong to the MSVC linker (link.exe).
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return Ok(());
    }

    println!("cargo::rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo::rustc-link-arg-bins=/MANIFESTINPUT:{MANIFEST}");
    // The manifest already says how to run (trustInfo); the linker must not
    // add its own copy.
    println!("cargo::rustc-link-arg-bins=/MANIFESTUAC:NO");

    // The linker takes a compiled resource file (.res) as one more input.
    // This writes it, instead of the resource compiler of the Windows SDK,
    // so that the build needs nothing else.
    let mut resources = resource(0, 0, &[]);
    resources.extend(icon(&fs::read(ICON)?)?);
    resources.extend(resource(RT_VERSION, 1, &version()?));
    let file = Path::new(&env::var("OUT_DIR")?).join("meiga.res");
    fs::write(&file, resources)?;
    println!("cargo::rustc-link-arg-bins={}", file.display());
    Ok(())
}

/// A resource of a .res file: its header (`RESOURCEHEADER`), with the type
/// and the name as numbers, in no language, and `data`. The file starts with
/// an empty one, of type 0.
fn resource(kind: u16, name: u16, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(32 + data.len() + 3);
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(32_u32.to_le_bytes());
    for value in [0xffff, kind, 0xffff, name] {
        bytes.extend(value.to_le_bytes());
    }
    // The version of the data, the flags, the language, and the version and
    // the characteristics of the resource.
    bytes.extend([0; 16]);
    bytes.extend(data);
    pad(&mut bytes);
    bytes
}

/// The resources of `ico`, an .ico file: each of its images, and the group
/// that has them all, 1, which is the icon of the program for Windows.
fn icon(ico: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    let slice = |start: usize, len: usize| {
        ico.get(start..start.saturating_add(len))
            .ok_or("meiga.ico is cut short")
    };
    let number = |start: usize| -> Result<usize, Box<dyn Error>> {
        Ok(u32::from_le_bytes(slice(start, 4)?.try_into()?) as usize)
    };
    if slice(0, 4)? != [0, 0, 1, 0] {
        return Err("meiga.ico is not an icon".into());
    }
    let count = u16::from_le_bytes(slice(4, 2)?.try_into()?);
    let mut resources = Vec::new();
    // The header of the file, and its entries, with the name of each image
    // where the file has its place.
    let mut group = slice(0, 6)?.to_vec();
    for image in 0..count {
        let entry = 6 + 16 * usize::from(image);
        let data = slice(number(entry + 12)?, number(entry + 8)?)?;
        let name = image + 1;
        resources.extend(resource(RT_ICON, name, data));
        group.extend(slice(entry, 12)?);
        group.extend(name.to_le_bytes());
    }
    resources.extend(resource(RT_GROUP_ICON, 1, &group));
    Ok(resources)
}

/// The name and the version of the program (`VS_VERSIONINFO`): the version
/// as numbers, and the texts that Windows shows, in English and UTF-16.
fn version() -> Result<Vec<u8>, Box<dyn Error>> {
    let number = |name: &str| -> Result<u32, Box<dyn Error>> { Ok(env::var(name)?.parse()?) };
    let version = env::var("CARGO_PKG_VERSION")?;
    let high = number("CARGO_PKG_VERSION_MAJOR")? << 16 | number("CARGO_PKG_VERSION_MINOR")?;
    let low = number("CARGO_PKG_VERSION_PATCH")? << 16;
    // VS_FIXEDFILEINFO: its signature and its own version, the version of
    // the file and of the product, the flags that count and the ones that it
    // has, a program (1) of Windows NT, and no subtype nor date.
    let fixed: Vec<u8> = [
        0xfeef_04bd,
        0x0001_0000,
        high,
        low,
        high,
        low,
        0x3f,
        0,
        0x0004_0004,
        1,
        0,
        0,
        0,
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect();
    let texts = [
        ("FileDescription", "meiga"),
        ("FileVersion", &version),
        ("InternalName", "meiga"),
        ("LegalCopyright", COPYRIGHT),
        ("OriginalFilename", "meiga.exe"),
        ("ProductName", "meiga"),
        ("ProductVersion", &version),
    ]
    .map(|(key, text)| {
        let text = utf16(text);
        // The length of a text is in characters, and not in bytes.
        block(key, 1, text.len() / 2, &text, &[])
    });
    let table = block("040904b0", 1, 0, &[], &texts);
    let languages = [0x09, 0x04, 0xb0, 0x04];
    let translation = block("Translation", 0, languages.len(), &languages, &[]);
    Ok(block(
        "VS_VERSION_INFO",
        0,
        fixed.len(),
        &fixed,
        &[
            block("StringFileInfo", 1, 0, &[], &[table]),
            block("VarFileInfo", 1, 0, &[], &[translation]),
        ],
    ))
}

/// A block of `VS_VERSIONINFO`: its length, the one of its value, whether it
/// is text (1) or not (0), its key, its value and its children, each part
/// from a multiple of 4 bytes.
fn block(key: &str, kind: u16, len: usize, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = vec![0; 2];
    bytes.extend((len as u16).to_le_bytes());
    bytes.extend(kind.to_le_bytes());
    bytes.extend(utf16(key));
    pad(&mut bytes);
    bytes.extend(value);
    for child in children {
        pad(&mut bytes);
        bytes.extend(child);
    }
    let len = bytes.len() as u16;
    bytes[..2].copy_from_slice(&len.to_le_bytes());
    bytes
}

/// `text` in UTF-16, with a null at its end.
fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain(Some(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Fills `bytes` with zeros up to a multiple of 4.
fn pad(bytes: &mut Vec<u8>) {
    bytes.resize(bytes.len().next_multiple_of(4), 0);
}
