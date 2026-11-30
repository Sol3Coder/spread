//! Platform integration that GPUI does not cover: the user's UI locale (for
//! the default interface language) and Windows file associations.

use anyhow::Result;

/// The user's preferred UI locale, e.g. `zh-CN`, when the platform exposes one.
pub fn ui_locale() -> Option<String> {
    platform::ui_locale()
}

/// Whether the current user's `.xlsx` files are registered to open with Spread.
pub fn xlsx_association_registered() -> bool {
    platform::xlsx_association_registered()
}

/// Registers or removes Spread as the `.xlsx` handler for the current user.
///
/// This only touches `HKEY_CURRENT_USER`, so it never needs elevation. Windows
/// may still keep a per-extension `UserChoice` that the user has to change in
/// Settings > Default apps; [`open_default_apps_settings`] opens that page.
pub fn set_xlsx_association(enabled: bool) -> Result<()> {
    platform::set_xlsx_association(enabled)
}

/// Opens the Windows "Default apps" settings page.
pub fn open_default_apps_settings() -> Result<()> {
    platform::open_default_apps_settings()
}

/// Re-attaches the console of the launching terminal, when there is one.
///
/// The release binary is a Windows GUI executable so that opening a workbook
/// does not flash a console window; without this the CLI modes would print
/// nowhere.
pub fn attach_parent_console() {
    platform::attach_parent_console();
}

/// Maximizes a window, or restores it when it is already maximized.
///
/// GPUI's `Window::zoom_window` only ever maximizes, so this asks Windows for
/// the real state and uses `ShowWindow`, which keeps Aero Snap and the restore
/// bounds consistent.
pub fn toggle_maximize(window: &gpui::Window) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsZoomed, SW_MAXIMIZE, SW_RESTORE, ShowWindowAsync,
        };

        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as *mut core::ffi::c_void;
        // SAFETY: the HWND comes from the live window handle; both calls only
        // read or schedule a state change for that window.
        let maximized = unsafe { IsZoomed(hwnd) != 0 };
        let command = if maximized { SW_RESTORE } else { SW_MAXIMIZE };
        unsafe {
            ShowWindowAsync(hwnd, command);
        }
    }
    #[cfg(not(windows))]
    {
        window.zoom_window();
    }
}

/// Whether this build can manage file associations at all.
pub const FILE_ASSOCIATIONS_SUPPORTED: bool = cfg!(windows);

#[cfg(windows)]
mod platform {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    use anyhow::{Context as _, Result, bail};
    use windows_registry::CURRENT_USER;

    /// ProgID that owns the `.xlsx` association while Spread is registered.
    const PROG_ID: &str = "Spread.xlsx";
    const CAPABILITIES_KEY: &str = r"Software\Spread\Capabilities";
    const EXTENSION_KEY: &str = r"Software\Classes\.xlsx";
    const PROG_ID_KEY: &str = r"Software\Classes\Spread.xlsx";
    const APPLICATION_KEY: &str = r"Software\Classes\Applications\spread.exe";

    pub fn ui_locale() -> Option<String> {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;

        // `LOCALE_NAME_MAX_LENGTH`, which Windows documents for this call.
        const LOCALE_NAME_MAX_LENGTH: usize = 85;

        let mut buffer = [0u16; LOCALE_NAME_MAX_LENGTH];
        // SAFETY: the buffer is owned for the duration of the call and the
        // length passed matches its capacity.
        let capacity = i32::try_from(buffer.len()).expect("locale buffer fits in i32");
        let written = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), capacity) };
        // The return value includes the trailing NUL and is 0 on failure.
        let len = usize::try_from(written).ok()?.checked_sub(1)?;
        Some(String::from_utf16_lossy(buffer.get(..len)?))
    }

    pub fn xlsx_association_registered() -> bool {
        let Ok(extension) = CURRENT_USER.open(EXTENSION_KEY) else {
            return false;
        };
        matches!(extension.get_string(""), Ok(value) if value.eq_ignore_ascii_case(PROG_ID))
    }

    pub fn set_xlsx_association(enabled: bool) -> Result<()> {
        if enabled {
            register()
        } else {
            unregister();
            Ok(())
        }?;
        notify_shell();
        Ok(())
    }

    /// Registers the association by writing [`association_entries`] under
    /// `HKEY_CURRENT_USER`, which never needs elevation.
    fn register() -> Result<()> {
        let exe = executable_path()?;
        for (key_path, name, value) in association_entries(&exe) {
            CURRENT_USER
                .create(&key_path)
                .with_context(|| format!("creating HKCU\\{key_path}"))?
                .set_string(name, value)
                .with_context(|| format!("writing {key_path}\\{name}"))?;
        }
        Ok(())
    }

    fn unregister() {
        // Remove only the values this app owns so another handler that the user
        // picked later is not clobbered.
        if let Ok(extension) = CURRENT_USER.open(EXTENSION_KEY) {
            if matches!(extension.get_string(""), Ok(value) if value.eq_ignore_ascii_case(PROG_ID))
            {
                let _ = extension.remove_value("");
            }
            if let Ok(open_with) = extension.open("OpenWithProgids") {
                let _ = open_with.remove_value(PROG_ID);
            }
        }

        let _ = CURRENT_USER.remove_tree(PROG_ID_KEY);
        let _ = CURRENT_USER.remove_tree(APPLICATION_KEY);
        let _ = CURRENT_USER.remove_tree(r"Software\Spread");

        if let Ok(registered) = CURRENT_USER.open(r"Software\RegisteredApplications") {
            let _ = registered.remove_value("Spread");
        }
    }

    fn executable_path() -> Result<String> {
        let exe = std::env::current_exe().context("locating the spread executable")?;
        Ok(exe.display().to_string())
    }

    /// The registry values that make Spread the `.xlsx` handler.
    ///
    /// Returned as data so the layout can be asserted without writing to the
    /// real registry. An empty `name` is the key's default value.
    fn association_entries(exe: &str) -> Vec<(String, &'static str, String)> {
        let open_command = format!("\"{exe}\" \"%1\"");
        let owned = |value: &str| value.to_owned();
        vec![
            // The ProgID describes what double-clicking a file launches.
            (owned(PROG_ID_KEY), "", owned("Spread Workbook")),
            (
                owned(PROG_ID_KEY),
                "FriendlyTypeName",
                owned("Spread Workbook"),
            ),
            (
                format!("{PROG_ID_KEY}\\DefaultIcon"),
                "",
                format!("\"{exe}\",0"),
            ),
            (
                format!("{PROG_ID_KEY}\\shell\\open\\command"),
                "",
                open_command.clone(),
            ),
            // Point the extension at the ProgID and offer Spread in "Open with".
            (owned(EXTENSION_KEY), "", owned(PROG_ID)),
            (
                format!("{EXTENSION_KEY}\\OpenWithProgids"),
                PROG_ID,
                String::new(),
            ),
            // Listing the binary under Applications makes it appear in the
            // "Open with" picker even when it is not the default handler.
            (owned(APPLICATION_KEY), "", owned("Spread")),
            (
                format!("{APPLICATION_KEY}\\shell\\open\\command"),
                "",
                open_command,
            ),
            // Capabilities feed Settings > Default apps, where the user can
            // confirm the association without knowing the ProgID.
            (owned(CAPABILITIES_KEY), "ApplicationName", owned("Spread")),
            (
                owned(CAPABILITIES_KEY),
                "ApplicationDescription",
                owned("Spreadsheet and table viewer"),
            ),
            (
                format!("{CAPABILITIES_KEY}\\FileAssociations"),
                ".xlsx",
                owned(PROG_ID),
            ),
            (
                owned(r"Software\RegisteredApplications"),
                "Spread",
                owned(CAPABILITIES_KEY),
            ),
        ]
    }

    fn notify_shell() {
        use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

        // SAFETY: both pointers are null, which SHChangeNotify accepts for an
        // association refresh.
        unsafe {
            SHChangeNotify(
                i32::try_from(SHCNE_ASSOCCHANGED).unwrap_or_default(),
                SHCNF_IDLIST,
                ptr::null(),
                ptr::null(),
            );
        }
    }

    pub fn open_default_apps_settings() -> Result<()> {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let operation = wide("open");
        let target = wide("ms-settings:defaultapps");
        // SAFETY: both strings are null-terminated UTF-16 buffers that outlive
        // the call.
        let result = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                operation.as_ptr(),
                target.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (result as isize) <= 32 {
            bail!("failed to open the Windows default apps settings");
        }
        Ok(())
    }

    fn wide(value: &str) -> Vec<u16> {
        OsStr::new(value).encode_wide().chain([0]).collect()
    }

    /// Attaches to the parent process' console and points the Rust standard
    /// streams at it, so CLI output works from a GUI-subsystem binary.
    pub fn attach_parent_console() {
        use std::fs::OpenOptions;
        use std::os::windows::io::AsRawHandle;

        use windows_sys::Win32::System::Console::{
            ATTACH_PARENT_PROCESS, AttachConsole, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
        };

        // SAFETY: AttachConsole takes no pointers; a failure just means there is
        // no parent console (for example when launched from Explorer).
        let attached = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
        if attached == 0 {
            return;
        }

        // Rust's stdout/stderr resolve their handles lazily, so replacing the
        // process standard handles here redirects the existing macros.
        for std_handle in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            let Ok(file) = OpenOptions::new().write(true).open("CONOUT$") else {
                continue;
            };
            let raw = file.as_raw_handle();
            // SAFETY: the handle stays valid because the file is leaked below.
            unsafe { SetStdHandle(std_handle, raw) };
            std::mem::forget(file);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn association_points_xlsx_at_the_spread_prog_id() {
            let entries = association_entries(r"C:\Program Files\Spread\spread.exe");

            let extension_default = entries
                .iter()
                .find(|(key, name, _)| key == EXTENSION_KEY && name.is_empty())
                .map(|(_, _, value)| value.as_str());
            assert_eq!(extension_default, Some(PROG_ID));

            let open_command = entries
                .iter()
                .find(|(key, _, _)| key == &format!("{PROG_ID_KEY}\\shell\\open\\command"))
                .map(|(_, _, value)| value.as_str());
            assert_eq!(
                open_command,
                Some(r#""C:\Program Files\Spread\spread.exe" "%1""#)
            );
        }

        #[test]
        fn association_entries_live_under_hkcu_software() {
            for (key, _, _) in association_entries(r"C:\spread.exe") {
                assert!(
                    key.starts_with(r"Software\"),
                    "{key} should be relative to HKEY_CURRENT_USER\\Software"
                );
            }
        }

        #[test]
        fn association_registers_capabilities_for_default_apps() {
            let entries = association_entries(r"C:\spread.exe");

            assert!(entries.iter().any(|(key, name, value)| {
                key.as_str() == r"Software\RegisteredApplications"
                    && *name == "Spread"
                    && value == CAPABILITIES_KEY
            }));
            assert!(entries.iter().any(|(key, name, value)| {
                key.as_str() == format!("{CAPABILITIES_KEY}\\FileAssociations")
                    && *name == ".xlsx"
                    && value == PROG_ID
            }));
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use anyhow::{Result, bail};

    pub fn ui_locale() -> Option<String> {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| std::env::var(name).ok())
    }

    pub fn xlsx_association_registered() -> bool {
        false
    }

    pub fn set_xlsx_association(_enabled: bool) -> Result<()> {
        bail!("file associations are only supported on Windows")
    }

    pub fn open_default_apps_settings() -> Result<()> {
        bail!("opening the default apps settings is only supported on Windows")
    }

    pub fn attach_parent_console() {}
}
