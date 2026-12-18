//! 应用的全部内容：组件、状态、事件处理与国际化。纯 Rust，无 JS / QuickJS。

use nsh_base::{button, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::platform::Locale;
use nsh_core::prelude::*;

/// 应用的根组件：由 main.rs 通过 `Root::of::<App>()` 挂载（对应 nsh.json 的 `"root"`）。
#[component]
pub fn App() -> impl IntoElement {
    let count = signal(0_u32);
    let locale = signal("zh-CN");

    let content = move || {
        view()
            .flex_1()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(move || theme().background)
            // t! 读取当前语言，语言变化时这段文本会就地更新。
            .child(text(move || t!("hello_world")).text_color(move || theme().primary))
            .child(text(move || format!("Count: {}", count.get())))
            .child(
                button()
                    .px(px(20.0))
                    .py(px(12.0))
                    .rounded(move || theme().radius)
                    .bg(move || theme().primary)
                    .active(|s| s.bg(move || theme().primary.opacity(0.9)))
                    .on_press(move || count.update(|c| *c += 1))
                    .child(text("Tap").text_color(move || theme().primary_foreground)),
            )
            // 在中文 / 英文之间切换，演示 nsh 的语言跟随。
            .child(
                button()
                    .px(px(20.0))
                    .py(px(12.0))
                    .rounded(move || theme().radius)
                    .on_press(move || {
                        let next = match locale.get() {
                            "zh-CN" => "en",
                            _ => "zh-CN",
                        };
                        locale.set(next);
                        set_locale(Locale::parse(next));
                    })
                    .child(text(move || t!("switch_language"))),
            )
    };

    // nsh 0.10 采用窗口模型 v2：宿主窗口默认不显示，根组件必须声明窗口，
    // 否则 run_app 只跑消息循环而永远不开窗（也就没有首帧、没有 nsh 日志）。
    app_window().id("main").content(content)
}
