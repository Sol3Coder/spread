//! UI language support.
//!
//! The viewer only has a handful of user-facing strings; they live in
//! [`Strings`] rather than in the widget code so the settings window can switch
//! languages without a restart.

use serde::{Deserialize, Serialize};

/// A UI language. [`Lang::detect`] picks the system language at startup; a
/// stored preference overrides it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Zh,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::En, Self::Zh];

    /// Label shown in the language picker, in the language itself.
    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Zh => "中文（简体）",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.trim().to_ascii_lowercase();
        match code.split(['-', '_']).next().unwrap_or_default() {
            "en" => Some(Self::En),
            "zh" => Some(Self::Zh),
            _ => None,
        }
    }

    /// Detects the preferred UI language from the environment, falling back to
    /// the system locale on Windows and to English when nothing matches.
    pub fn detect() -> Self {
        Self::from_env()
            .or_else(|| {
                crate::system::ui_locale()
                    .as_deref()
                    .and_then(Self::from_code)
            })
            .unwrap_or(Self::En)
    }

    fn from_env() -> Option<Self> {
        ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"]
            .into_iter()
            .filter_map(|name| std::env::var(name).ok())
            .find_map(|value| Self::from_code(&value))
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Self::En => &Strings::EN,
            Self::Zh => &Strings::ZH,
        }
    }

    /// Font family used for UI text. Chinese needs a CJK-capable family, and on
    /// Windows the default `Segoe UI` has no Han glyphs of its own.
    pub fn ui_font_family(self) -> &'static str {
        #[cfg(target_os = "windows")]
        {
            match self {
                Self::En => "Segoe UI",
                Self::Zh => "Microsoft YaHei UI",
            }
        }
        #[cfg(target_os = "macos")]
        {
            match self {
                Self::En => "Helvetica Neue",
                Self::Zh => "PingFang SC",
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            match self {
                Self::En => "sans-serif",
                Self::Zh => "Noto Sans CJK SC",
            }
        }
    }
}

pub struct Strings {
    // Splash window
    pub open_file: &'static str,
    pub opening_prefix: &'static str,
    pub opening_workbook: &'static str,
    pub version_prefix: &'static str,
    // Menus
    pub app_menu: &'static str,
    pub menu_services: &'static str,
    pub menu_quit: &'static str,
    pub menu_file: &'static str,
    pub menu_open: &'static str,
    pub menu_find: &'static str,
    pub menu_close_file: &'static str,
    pub menu_settings: &'static str,
    // Spreadsheet chrome
    pub searching: &'static str,
    pub no_results: &'static str,
    pub count_label: &'static str,
    pub label_separator: &'static str,
    pub sum: &'static str,
    pub mean: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    // Preview-only notice
    pub preview_hint: &'static str,
    pub preview_notice: &'static str,
    pub preview_notice_dismiss: &'static str,
    pub preview_notice_disable_hint: &'static str,
    // Settings window
    pub settings_title: &'static str,
    pub settings_language: &'static str,
    pub settings_language_system: &'static str,
    pub settings_language_hint: &'static str,
    pub settings_preview_section: &'static str,
    pub settings_preview_notice: &'static str,
    pub settings_preview_notice_hint: &'static str,
    pub settings_windows: &'static str,
    pub settings_associate_xlsx: &'static str,
    pub settings_associate_hint: &'static str,
    pub settings_association_on: &'static str,
    pub settings_association_off: &'static str,
    pub settings_association_unsupported: &'static str,
    pub settings_association_failed: &'static str,
    pub settings_association_denied: &'static str,
    pub settings_open_default_apps: &'static str,
    pub settings_close: &'static str,
    pub settings_restart_explorer_hint: &'static str,
}

impl Strings {
    /// `Opening foo.xlsx…` / `正在打开 foo.xlsx…`
    pub fn opening(&self, filename: &str) -> String {
        format!("{} {filename}…", self.opening_prefix)
    }

    pub fn version(&self, version: &str) -> String {
        format!("{} {version}", self.version_prefix)
    }

    /// `Count: 3` / `计数：3`
    pub fn count(&self, cells: usize) -> String {
        format!("{}{}{cells}", self.count_label, self.label_separator)
    }

    pub fn summary_label(&self, metric: SummaryMetricKey) -> &'static str {
        match metric {
            SummaryMetricKey::Sum => self.sum,
            SummaryMetricKey::Mean => self.mean,
            SummaryMetricKey::Min => self.min,
            SummaryMetricKey::Max => self.max,
        }
    }

    const EN: Self = Self {
        open_file: "Open file",
        opening_prefix: "Opening",
        opening_workbook: "Opening workbook…",
        version_prefix: "Version",
        app_menu: "Spread",
        menu_services: "Services",
        menu_quit: "Quit Spread",
        menu_file: "File",
        menu_open: "Open...",
        menu_find: "Find",
        menu_close_file: "Close File",
        menu_settings: "Settings...",
        searching: "Searching…",
        no_results: "No results",
        count_label: "Count",
        label_separator: ": ",
        sum: "Sum",
        mean: "Mean",
        min: "Min",
        max: "Max",
        preview_hint: "Preview only · edit in Excel",
        preview_notice: "Spread is a quick previewer. Use Excel or equivalent software to edit and save workbooks.",
        preview_notice_dismiss: "Got it",
        preview_notice_disable_hint: "Hide this in Settings",
        settings_title: "Settings",
        settings_language: "Language",
        settings_language_system: "System default",
        settings_language_hint: "The interface language updates immediately.",
        settings_preview_section: "Preview notice",
        settings_preview_notice: "Show the preview notice when opening a file",
        settings_preview_notice_hint: "The title bar keeps a short \"preview only\" reminder either way.",
        settings_windows: "Windows integration",
        settings_associate_xlsx: "Open .xlsx files with Spread",
        settings_associate_hint: "Registers Spread for the current user. Windows may still ask you to confirm the default app.",
        settings_association_on: "Associations registered",
        settings_association_off: "Associations not registered",
        settings_association_unsupported: "File associations are only available on Windows.",
        settings_association_failed: "Could not update the file association",
        settings_association_denied: "Windows denied the registry write. Security software or a restricted account can block it; the \"Open Windows default apps\" button still works.",
        settings_open_default_apps: "Open Windows default apps",
        settings_close: "Close",
        settings_restart_explorer_hint: "If Explorer keeps the old icon, restart it or sign out.",
    };

    const ZH: Self = Self {
        open_file: "打开文件",
        opening_prefix: "正在打开",
        opening_workbook: "正在打开工作簿…",
        version_prefix: "版本",
        app_menu: "Spread",
        menu_services: "服务",
        menu_quit: "退出 Spread",
        menu_file: "文件",
        menu_open: "打开…",
        menu_find: "查找",
        menu_close_file: "关闭文件",
        menu_settings: "设置…",
        searching: "搜索中…",
        no_results: "无结果",
        count_label: "计数",
        label_separator: "：",
        sum: "求和",
        mean: "平均值",
        min: "最小值",
        max: "最大值",
        preview_hint: "仅预览 · 编辑请用 Excel",
        preview_notice: "本程序仅提供快速预览，标准编辑修改请使用 Excel 或同等软件。",
        preview_notice_dismiss: "知道了",
        preview_notice_disable_hint: "可在设置中关闭",
        settings_title: "设置",
        settings_language: "界面语言",
        settings_language_system: "跟随系统",
        settings_language_hint: "切换后界面会立即更新。",
        settings_preview_section: "预览提示",
        settings_preview_notice: "打开文件时显示预览提示",
        settings_preview_notice_hint: "关闭后标题栏仍会保留简短的“仅预览”标记。",
        settings_windows: "Windows 集成",
        settings_associate_xlsx: "使用 Spread 打开 .xlsx 文件",
        settings_associate_hint: "仅为当前用户注册文件关联；Windows 仍可能要求你在“默认应用”中确认。",
        settings_association_on: "已关联 .xlsx 文件",
        settings_association_off: "尚未关联 .xlsx 文件",
        settings_association_unsupported: "文件关联仅在 Windows 上可用。",
        settings_association_failed: "更新文件关联失败",
        settings_association_denied: "Windows 拒绝了注册表写入：安全软件或受限账户可能拦截了操作；仍可使用下方的“打开 Windows 默认应用设置”手动选择 Spread。",
        settings_open_default_apps: "打开 Windows 默认应用设置",
        settings_close: "关闭",
        settings_restart_explorer_hint: "如果资源管理器仍显示旧图标，请重启资源管理器或重新登录。",
    };
}

/// Identifies a summary metric without depending on the view module's enum, so
/// this module stays free of UI types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryMetricKey {
    Sum,
    Mean,
    Min,
    Max,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_language_codes() {
        assert_eq!(Lang::from_code("zh-CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_code("zh_Hans_CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_code("en-US"), Some(Lang::En));
        assert_eq!(Lang::from_code("fr-FR"), None);
    }

    #[test]
    fn formats_localized_status_strings() {
        assert_eq!(Lang::En.strings().version("0.0.1"), "Version 0.0.1");
        assert_eq!(Lang::Zh.strings().version("0.0.1"), "版本 0.0.1");
        assert_eq!(Lang::En.strings().count(3), "Count: 3");
        assert_eq!(Lang::Zh.strings().count(3), "计数：3");
        assert_eq!(
            Lang::Zh.strings().opening("book.xlsx"),
            "正在打开 book.xlsx…"
        );
        assert_eq!(
            Lang::En.strings().opening("book.xlsx"),
            "Opening book.xlsx…"
        );
    }

    #[test]
    fn uses_a_cjk_capable_font_for_chinese() {
        assert_ne!(
            Lang::Zh.ui_font_family(),
            Lang::En.ui_font_family(),
            "Chinese needs a CJK font family"
        );
    }

    #[test]
    fn translates_summary_metrics() {
        assert_eq!(
            Lang::En.strings().summary_label(SummaryMetricKey::Sum),
            "Sum"
        );
        assert_eq!(
            Lang::Zh.strings().summary_label(SummaryMetricKey::Sum),
            "求和"
        );
        assert_eq!(
            Lang::Zh.strings().summary_label(SummaryMetricKey::Max),
            "最大值"
        );
    }
}
