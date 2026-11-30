# Repository Guidelines

## Project Structure & Module Organization

This is a small Rust GPUI spreadsheet viewer.

- `src/main.rs` handles CLI parsing, window startup, and app lifecycle.
- `src/workbook.rs` loads CSV/XLSX files, parses workbook metadata, formats displayed values, and exposes the in-memory sheet model.
- `src/view.rs` renders the spreadsheet with GPUI, including headers, cells, scrolling, and scrollbars.
- `src/i18n.rs` holds the English and Chinese UI strings and language detection; add new user-facing text there instead of hard-coding it.
- `src/settings.rs` loads/saves `%APPDATA%\Spread\settings.json` (Windows) and resolves the interface language.
- `src/settings_window.rs` renders the settings window (language, preview-notice toggle, Windows `.xlsx` association).
- `src/system.rs` wraps everything GPUI does not cover on Windows: UI locale, `HKEY_CURRENT_USER` file association registration, maximize/restore, console re-attach.
- `src/ui.rs` draws the frameless window chrome (minimize/maximize/close, drag area).
- `src/test_support.rs` provides a writable scratch directory for tests, falling back to `target/test-scratch` when `%TEMP%` is locked down.
- `packaging/macos/Info.plist` defines the macOS app bundle metadata and file associations used by Finder.
- `packaging/windows/Spread.ico` is the Windows app icon embedded into `spread.exe` by `build.rs`.
- `scripts/build-windows.ps1` locates the Windows SDK `fxc.exe` and builds the Windows release binary.
- `scripts/xlsx_inspect.py` is an openpyxl-based reference inspector for comparing XLSX display output.
- `cloud-usage.xlsx` and `pydantic-by-numbers.xlsx` are local fixture workbooks used by tests and manual verification.

Unit tests live inline in the Rust modules under `#[cfg(test)]`.

## Build, Test, and Development Commands

- `make help`: list supported Make recipes.
- `make install`: build the project and install pre-commit hooks.
- `make install-pkg`: install the CLI binary and `Spread.app` bundle, register it with Launch Services, and set defaults when `duti` is available.
- `make macos-app`: build and install only the macOS app bundle. Override `APP_DIR=/Applications/Spread.app` if needed.
- `make windows-release` / `./scripts/build-windows.ps1`: build the Windows release binary; needs the Windows SDK `fxc.exe` (the script sets `GPUI_FXC_PATH`).
- `make format`: run `cargo fmt --all`.
- `make check`: run `cargo clippy --all-targets -- -D warnings`.
- `make test`: run all Rust unit tests.
- `cargo run -- pydantic-by-numbers.xlsx`: open a workbook in the GPUI viewer.
- `cargo run -- --display json pydantic-by-numbers.xlsx`: print the Rust sheet inspection JSON.
- `uv run scripts/xlsx_inspect.py --json pydantic-by-numbers.xlsx`: print the openpyxl reference JSON.
- `spread --associate-xlsx` / `spread --unassociate-xlsx`: register or remove the per-user `.xlsx` association (Windows only).

## Coding Style & Naming Conventions

Use standard Rust formatting via `cargo fmt`. Keep code modular: parsing and formatting belong in `workbook.rs`; rendering and input handling belong in `view.rs`; CLI concerns stay in `main.rs`.

Prefer descriptive snake_case names for functions and variables. Types use UpperCamelCase. Keep comments sparse and only add them when they explain non-obvious behavior or API constraints.

## Testing Guidelines

Use Rust unit tests with `#[test]`, colocated with the module being tested. Name tests after the behavior, for example `formats_percentage_values` or `loads_pydantic_by_numbers_dollar_formats`.

At the end of every run, you MUST run `make check` and fix any issues. If the change is testable or could affect behavior, you MUST also run `make test` and fix any failures.

```sh
make check
make test
```

For XLSX display behavior, compare Rust JSON output against the Python reference script when practical.

## macOS App Bundle

Finder integration depends on `packaging/macos/Info.plist`. When adding support for a new file format, update all three places together: loader dispatch in `src/workbook.rs`, CLI/user docs, and the app bundle document types in `Info.plist` (`CFBundleTypeExtensions` and `LSItemContentTypes`). Re-run `make install-pkg` after changing app metadata so Launch Services sees the new associations.

## Windows Notes

The binary links as a GUI executable (`windows_subsystem = "windows"`) so that opening a workbook never flashes a console; `system::attach_parent_console()` re-attaches a terminal for the CLI modes. Frameless windows draw their own caption buttons in `src/ui.rs`, which call `Window` APIs directly and stop event propagation. User-facing text belongs in `src/i18n.rs` (both languages); GPUI's windows use `src/settings_window.rs` for preferences. Registry work stays under `HKEY_CURRENT_USER` in `src/system.rs` so it never needs elevation.

Workbook windows open maximized and the layout stretches to the window: `SheetLayout::fill_viewport_width` widens columns evenly when the sheet is narrower than the viewport, and `content_column_widths` measures CSV/Parquet columns from the first rows (XLSX keeps its own widths). The rendered layout is cached in `SpreadsheetViewer::rendered_layout` because pointer-to-column mapping during freeze drags must use the stretched widths. The "preview only" banner is controlled by `settings.preview_notice`; its height must be subtracted in `render` and passed to `scrollbar_visibility_for_window_size`.

`[profile.dev] debug = 0` is deliberate: MSVC 14.51 fails to record `/Z7` commands for some C sources (`cl: D8050`), which breaks `cargo test`/`cargo clippy` on Windows.

## Commit & Pull Request Guidelines

This repository currently has no commit history, so there is no established commit convention. Use short, imperative commit messages such as `Add percentage formatting` or `Fix horizontal scroll sync`.

Pull requests should include a concise description, the files or behavior changed, and verification commands run. Include screenshots or short screen recordings for GPUI rendering or scrolling changes.
