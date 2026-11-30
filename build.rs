use std::{env, fs, io, path::Path};

const INFO_PLIST: &str = "packaging/macos/Info.plist";
const VERSION_KEYS: &[&str] = &["CFBundleVersion", "CFBundleShortVersionString"];

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed={INFO_PLIST}");

    let version = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION is set by Cargo");
    update_info_plist(Path::new(INFO_PLIST), &version)?;

    #[cfg(windows)]
    embed_windows_resources(&version);

    Ok(())
}

fn update_info_plist(path: &Path, version: &str) -> io::Result<()> {
    let plist = fs::read_to_string(path)?;
    let updated = update_plist_versions(&plist, version);

    if updated != plist {
        fs::write(path, updated)?;
    }

    Ok(())
}

fn update_plist_versions(plist: &str, version: &str) -> String {
    let mut updated = plist.to_owned();

    for key in VERSION_KEYS {
        let marker = format!("<key>{key}</key>");
        let Some(marker_start) = updated.find(&marker) else {
            continue;
        };
        let after_marker = marker_start + marker.len();
        let Some(string_start_offset) = updated[after_marker..].find("<string>") else {
            continue;
        };
        let value_start = after_marker + string_start_offset + "<string>".len();
        let Some(string_end_offset) = updated[value_start..].find("</string>") else {
            continue;
        };
        let value_end = value_start + string_end_offset;

        updated.replace_range(value_start..value_end, version);
    }

    updated
}

/// Embeds the Spread icon and a version resource into `spread.exe`, so Explorer
/// and the taskbar show the app icon and file properties instead of the generic
/// Rust binary defaults.
#[cfg(windows)]
fn embed_windows_resources(version: &str) {
    const ICON: &str = "packaging/windows/Spread.ico";
    const DESCRIPTION: &str = "Spreadsheet and table viewer";

    println!("cargo:rerun-if-changed={ICON}");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by Cargo");
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is set by Cargo");
    let icon = Path::new(&manifest_dir).join(ICON);
    let icon = icon.display().to_string().replace('\\', "/");
    let (major, minor, patch) = version_numbers(version);

    // rc.exe resolves the icon relative to its own directory reliably only for
    // absolute paths, and keeping the script in OUT_DIR avoids committing a
    // resource file that has to repeat the crate version.
    let script = format!(
        r#"1 ICON "{icon}"

1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "FileDescription", "{DESCRIPTION}"
            VALUE "FileVersion", "{version}"
            VALUE "ProductName", "Spread"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );
    let script_path = Path::new(&out_dir).join("spread.rc");
    fs::write(&script_path, script).expect("failed to write the generated Windows resource script");

    embed_resource::compile(&script_path, embed_resource::NONE)
        .manifest_optional()
        .expect("failed to compile the Windows resource script");
}

#[cfg(windows)]
fn version_numbers(version: &str) -> (u16, u16, u16) {
    let parse = |part: &str| {
        part.trim_end_matches(|c: char| !c.is_ascii_digit())
            .parse::<u16>()
            .unwrap_or(0)
    };
    let mut parts = version.split('.').map(parse);
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}
