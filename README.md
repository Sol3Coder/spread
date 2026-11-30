# spread

[![ci](https://github.com/samuelcolvin/spread/actions/workflows/ci.yml/badge.svg)](https://github.com/samuelcolvin/spread/actions/workflows/ci.yml)

A simple, fast spreadsheet viewer written in Rust using [GPUI](https://www.gpui.rs/).

Editing is not supported.

> [!NOTE]
> As with most things in 2026, the code here was almost entirely written by AI - using both Codex + GPT-5.5 and Claude Code + Opus 4.7 1M.

---

> [!NOTE]
> No PRs, they don't make sense on majority AI generated code like this. If you want a feature, please create an issue, if you really want to help, include the proposed prompt in the issue.

## Why

I wanted a quick way to view spreadsheets locally, without the need to open a document in Google sheets.

Features:

- supports CSV, Parquet, and XLSX file formats
- loads 30M row Parquet files in 112ms
- supports copy and paste to Google sheets or excel
- displays formatting such as dates, currency, percentages, bold text, colors, and column/row dimensions
- `--display xml` mode from the CLI to make it easy for LLMs to "view" spreadsheets

<p align="center">
  <img src="./examples/construction-business-plan.png" alt="Spread UI Excel example" width="600"><br>
  <em>Example of rendering xlsx file</em>
</p>

<p align="center">
  <img src="./examples/parquet.png" alt="Spread UI Parquet example" width="600"><br>
  <em>Example of rendering large Parquet file</em>
</p>

## Install

Install the binary locally:

```sh
make install-macos
```

(If you're not on macOS, your mileage may vary, try `make install-cli` instead.)

On macOS, this also installs `Spread.app` to `~/Applications`, registers it with Finder, and sets it as the default app for `.xlsx`, `.csv`, and `.parquet` when [`duti`](https://github.com/moretension/duti) is installed. Without `duti`, use Finder's Get Info panel to choose Spread and click "Change All...".

### macOS build requirements

`gpui` compiles Metal shaders at build time, so full Xcode (not just the Command Line Tools) is required. If the build fails with `unable to find utility "metal"` or `missing Metal Toolchain`, run:

1. Install Xcode from the [Mac App Store](https://apps.apple.com/app/xcode/id497799835) (free, ~10 GB).
2. Launch it once and accept the license, then continue with the Metal Toolchain setup:

```sh
sudo xcodebuild -license accept
sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
xcodebuild -downloadComponent MetalToolchain   # required on recent macOS even with Xcode installed
xcrun metal --version                          # verify the toolchain is reachable
cargo clean && make install-macos
```

### Windows build requirements

`gpui` compiles its DirectX shaders at build time with the DirectX shader compiler (`fxc.exe`) from the Windows 10/11 SDK, and the binary is linked with the MSVC toolchain.

1. Install the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload (MSVC linker + Windows SDK).
2. Make `fxc.exe` discoverable. It ships with the Windows SDK under `C:\Program Files (x86)\Windows Kits\10\bin\<version>\x64\`; either add that directory to `PATH`, or point `GPUI_FXC_PATH` at the executable.
3. Build the release binary:

```powershell
./scripts/build-windows.ps1
```

The script locates `fxc.exe`, exports `GPUI_FXC_PATH`, runs `cargo build --release --locked`, and prints the path of the resulting `spread.exe` (`target\release\spread.exe` by default). Plain `cargo build --release` works too once `fxc.exe` is on `PATH` or `GPUI_FXC_PATH` is set.

The Windows build embeds the Spread icon and version metadata, so Explorer and the taskbar show the app icon, and it links as a GUI executable so opening a workbook never flashes a console window. Keyboard shortcuts use Ctrl where macOS uses Cmd: `Ctrl+C` copies the selection, `Ctrl+F` finds, `Ctrl+O` opens a file, `Ctrl+,` opens settings.

### Viewing behaviour

- On Windows a workbook opens maximized; restoring it keeps the 1100x720 default as the restore size.
- The grid is stretched to the window width: columns grow evenly until the sheet fills the content area, so small sheets no longer leave a blank strip on the right.
- CSV and Parquet files have no column widths of their own, so columns are measured from the first 200 rows (wide characters count double). A column is capped at 360 px; when the sheet is still wider than the window, the horizontal scrollbar appears. The vertical scrollbar only appears when the rows do not fit.
- A banner under the title bar and a small badge in the title bar remind you that Spread only previews workbooks and that editing needs Excel or equivalent software. Dismiss the banner with its button, or turn it off for good in Settings; the choice is stored in `%APPDATA%\Spread\settings.json`.

### Windows integration

When Spread is the active window it draws its own title bar with minimize, maximize/restore (double-click the title bar) and close buttons, sized for the current DPI. Windows sizes the initial window to 90% of the primary display, so 150%-scaled laptops still get a window that fits, and sets a minimum window size so the grid stays usable.

The **Settings** window (gear button in the title bar, the "Settings" link on the splash screen, `Ctrl+,`, or the Spread/File menu) contains:

- **Language**: follow the system locale, or force English / 中文（简体）. The choice is stored in `%APPDATA%\Spread\settings.json` and applied to every open window immediately. Chinese switches the UI font to Microsoft YaHei UI so Han glyphs render correctly.
- **Open .xlsx files with Spread**: registers Spread as the `.xlsx` handler for the current user (`HKEY_CURRENT_USER\Software\Classes`, no elevation needed) so double-clicking a workbook opens it in Spread, and adds Spread to the Windows "Default apps" list. The same registration is available from the CLI:

```powershell
spread --associate-xlsx     # register the .xlsx association
spread --unassociate-xlsx   # remove it again
```

Windows may keep a previous per-extension choice; the **Open Windows default apps** button in the settings window opens the page where the user can confirm Spread. Some security products block registry writes from unsigned binaries, in which case the settings window shows the error and the same page is the fallback.

## Usage

Then open a file with:

```sh
spread path/to/file.xlsx
```

or:

```sh
spread path/to/file.csv
```

or:

```sh
spread path/to/file.parquet
```

Useful CLI modes:

```sh
spread --list-sheets path/to/file.xlsx
spread --sheet Summary path/to/file.xlsx
spread --sheet 2 --display json path/to/file.xlsx
spread --sheet 2 --display xml path/to/file.xlsx
spread --sheet 2 --display table path/to/file.xlsx
spread --display audit path/to/file.xlsx
spread --associate-xlsx
spread --unassociate-xlsx
```

`--sheet` accepts a sheet name or 1-based sheet index. `--display` can be `gui`, `json`, `xml`, `table`, or `audit`.
