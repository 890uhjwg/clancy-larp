//! The launcher's icon (`assets/clancy.ico`, the brand kit's) in its executable, for Explorer,
//! shortcuts and the taskbar: a resource file (`.res`) written here from the icon's images, with
//! no resource compiler, and handed to the linker, which takes `.res` files as they are.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/clancy.ico");
    let windows_msvc = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !windows_msvc {
        return;
    }
    let ico = std::fs::read("assets/clancy.ico").expect("assets/clancy.ico");
    let res = icon_res(&ico).expect("assets/clancy.ico is an icon file");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("clancy-launcher-icon.res");
    std::fs::write(&out, res).expect("the icon's resource file written");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// A 32-bit resource file holding the icon file `ico`: each image an `RT_ICON` (ids from 1)
/// and their directory the `RT_GROUP_ICON` 1, the executable's icon.
fn icon_res(ico: &[u8]) -> Option<Vec<u8>> {
    const RT_ICON: u16 = 3;
    const RT_GROUP_ICON: u16 = 14;
    let u16_at = |at: usize| Some(u16::from_le_bytes(ico.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(ico.get(at..at + 4)?.try_into().ok()?));
    if u16_at(0)? != 0 || u16_at(2)? != 1 {
        return None;
    }
    let count = u16_at(4)?;
    // The empty entry every resource file starts with.
    let mut res = resource(0, 0, &[]);
    let mut group = Vec::new();
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&count.to_le_bytes());
    for i in 0..count {
        let entry = 6 + 16 * usize::from(i);
        let size = u32_at(entry + 8)?;
        let offset = u32_at(entry + 12)? as usize;
        let image = ico.get(offset..offset.checked_add(size as usize)?)?;
        let id = i + 1;
        res.extend(resource(RT_ICON, id, image));
        // Width, height, colours, reserved as in the file; one plane; its bits, size and id.
        group.extend_from_slice(ico.get(entry..entry + 4)?);
        group.extend_from_slice(&1u16.to_le_bytes());
        group.extend_from_slice(&u16_at(entry + 6)?.to_le_bytes());
        group.extend_from_slice(&size.to_le_bytes());
        group.extend_from_slice(&id.to_le_bytes());
    }
    res.extend(resource(RT_GROUP_ICON, 1, &group));
    Some(res)
}

/// One resource of a `.res` file: its header (type and name as ordinals, US English) and data,
/// each to a four-byte boundary.
fn resource(kind: u16, name: u16, data: &[u8]) -> Vec<u8> {
    let mut header = Vec::new();
    header.extend_from_slice(&(data.len() as u32).to_le_bytes());
    header.extend_from_slice(&32u32.to_le_bytes());
    for ordinal in [kind, name] {
        header.extend_from_slice(&0xFFFFu16.to_le_bytes());
        header.extend_from_slice(&ordinal.to_le_bytes());
    }
    header.extend_from_slice(&0u32.to_le_bytes()); // data version
    let flags: u16 = if kind == 0 { 0 } else { 0x1010 }; // moveable, discardable
    header.extend_from_slice(&flags.to_le_bytes());
    header.extend_from_slice(&(if kind == 0 { 0u16 } else { 0x0409 }).to_le_bytes());
    header.extend_from_slice(&0u32.to_le_bytes()); // version
    header.extend_from_slice(&0u32.to_le_bytes()); // characteristics
    let mut out = header;
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
    out
}
