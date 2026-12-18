//! 桌面入口：`cargo run` 直接在本机原生后端运行本应用。
//! Windows 使用 Win32 + Direct2D，Linux 使用 GTK 4；不附带任何 JS / QuickJS。
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use flexi_logger::{Logger, LoggerHandle};
use nsh_core::element::Root;
use nsh_core::i18n::Translations;

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
compile_error!("本模板只支持 Windows 与 Linux 桌面端；其他平台请使用 nsh CLI 与官方模板。");

// 应用 id 由 cargo-generate 生成的 UUID 保证唯一，用于单实例检测与任务栏分组。
const APP_ID: &str = "com.example.{{ crate_name }}.{{ app_instance_id }}";
const APP_TITLE: &str = "{{ project-name }}";

// 翻译在构建时从 locales/ 生成；纯 Cargo 构建需由应用自己注入（见下方 translations）。
// 这里直接内嵌一份 JSON，格式与 nsh 从 locales/ 生成的一致。
const TRANSLATIONS_JSON: &str = include_str!("../translations.json");

/// debug 模式：日志输出到终端（彩色），级别由 RUST_LOG 控制，默认 info。
#[cfg(debug_assertions)]
fn init_logging() -> LoggerHandle {
    Logger::try_with_env_or_str("info")
        .expect("初始化日志失败")
        .start()
        .expect("启动日志失败")
}

/// 用户配置目录：Windows 取 `%APPDATA%`，Linux 取 `$XDG_CONFIG_HOME`（缺省 `$HOME/.config`）。
/// 仅 release 写日志文件时需要，故只在 release 编译，避免 debug 构建出现未使用代码/依赖。
#[cfg(not(debug_assertions))]
fn config_dir() -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from);
    #[cfg(target_os = "linux")]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config"))
        });

    base.expect("无法获取配置目录（请设置 APPDATA 或 XDG_CONFIG_HOME / HOME）")
}

/// release 模式：日志写入按天滚动的文件，保留最近 7 天。
/// 返回的 handle 需在 main 存活期间保持存活。
#[cfg(not(debug_assertions))]
fn init_logging() -> LoggerHandle {
    use flexi_logger::{Age, Cleanup, Criterion, FileSpec, Naming};

    let log_dir = config_dir().join("{{ project-name }}").join("logs");
    std::fs::create_dir_all(&log_dir).expect("无法创建日志目录");

    Logger::try_with_env_or_str("info")
        .expect("初始化日志失败")
        .log_to_file(
            FileSpec::default()
                .directory(log_dir)
                .basename("{{ project-name }}"),
        )
        .rotate(
            Criterion::Age(Age::Day),
            Naming::Timestamps,
            Cleanup::KeepLogFiles(7),
        )
        .start()
        .expect("启动日志失败")
}

fn main() -> impl std::process::Termination {
    // debug → 终端，release → 滚动文件(配置目录/{{ project-name }}/logs)
    // flexi_logger 直接作为 log crate 的全局 logger，自动接收 nsh 内部的日志。
    let _logger = init_logging();

    // 显式打一条启动日志：debug 下终端默认就有输出，便于确认应用已启动、日志链路正常。
    // nsh 自身多在首帧呈现后才记日志，若只依赖框架日志，窗口异常时终端会一片空白。
    log::info!("应用启动: {APP_ID}");

    let translations = Translations::from_json(TRANSLATIONS_JSON).expect("内置翻译 JSON 无效");
    let root = Root::of::<{{ crate_name }}_app::App>().translations(translations);

    platform::run_app(
        platform::AppSource::Rust(root),
        platform::AppOptions {
            title: APP_TITLE.to_owned(),
            app_id: APP_ID.to_owned(),
            size: (480, 640),
            // 单实例：再次启动时把参数交给已运行的实例，并把它的窗口置前。
            single_instance: true,
            ..Default::default()
        },
    )
}
