# {{ project-name }}

基于 [Native Shell](https://nsh.dev/zh-CN/)（nsh）的桌面应用模板。纯 Rust 编写，**不附带 JS / QuickJS**，
**不使用 `nsh` CLI 或 `nsh build`**，直接用 `cargo run` 在本机原生后端启动。

## 特性

- **纯 Rust 应用**：组件、状态、事件处理全部是 Rust，二进制里没有 JavaScript 虚拟机。
- **仅桌面端**：Windows（主要，Win32 + Direct2D + DirectWrite）与 Linux（GTK 4 + Pango）。
  按目标系统条件链接对应后端，不引入 macOS / 移动端 / Web / TUI 的运行时。
- **无需 nsh 命令行**：`cargo run` 直接调用平台后端的 `run_app(AppSource::Rust(..))` 挂载根组件；
  `cargo build --release` 产出可执行文件。不依赖 `nsh init/run/build/package`。
- **Workspace 结构**：根 `Cargo.toml` + `{{ project-name }}-app` crate。
- **单实例**：由 `AppOptions::single_instance` 提供，实例 id 由 cargo-generate 生成的 UUID 拼出。
- **i18n**：nsh 自带的 `t!` / `set_locale`，内置中英两种翻译（`translations.json`）。
- **日志**：基于 nsh 原生使用的 `log` crate，用 `flexi_logger` 作后端（**不涉及 tracing / 桥接层**）。
  debug 输出到终端（彩色），并在启动时打一条启动日志；release 输出到按天滚动、保留 7 天的文件
  （Windows `%APPDATA%`、Linux `$XDG_CONFIG_HOME`/`$HOME/.config` 下的 `{{ project-name }}/logs`，无需额外依赖）。
  `RUST_LOG` 控制级别（默认 `info`）；nsh 内部的 `log` 日志自动一并收集。
- **cargo-generate**：生成项目时自动注入唯一的 `app_instance_id`。

## 项目结构

```
.
├── {{ project-name }}-app/
│   ├── src/
│   │   ├── lib.rs            # App 根组件：UI、signal、i18n、主题
│   │   └── main.rs           # cargo run 的桌面入口：日志 + run_app
│   ├── translations.json     # 内置翻译（nsh Translations 格式）
│   └── Cargo.toml
├── .cargo/config.toml        # MSVC 静态链接 + 依赖的 dev profile 优化
├── .github/workflows/        # Windows + Linux 构建 CI
├── cargo-generate.toml
├── pre-script.rhai           # 生成唯一 app_instance_id
└── Cargo.toml                # Workspace 根
```

## 快速开始

需要 Rust 1.85+（edition 2024）。用 cargo-generate 生成本模板后：

```bash
cargo run
```

发布构建：

```bash
cargo build --release
# 可执行文件：target/release/{{ project-name }}-app[.exe]
```

日志级别：

```bash
RUST_LOG=info cargo run          # Linux / macOS
$env:RUST_LOG="info"; cargo run  # Windows PowerShell
```

### 系统依赖

- **Windows 10 1809+**：构建需要带“使用 C++ 的桌面开发”工作负载的 Visual Studio Build Tools
  与 Windows SDK；网页视图才需要 WebView2 Runtime（本模板不使用网页视图）。
- **Linux**：GTK 4.14+ 及其开发包与 clang（Ubuntu 24.04+）：

  ```bash
  sudo apt-get install -y libgtk-4-dev clang
  ```

## 说明

- 本模板刻意绕开 `nsh` CLI，适合“只做桌面、只要纯 Rust、用熟悉的 cargo 工作流”的场景。
  如需 iOS / Android / Web / 热更新 / 签名打包等能力，请改用 `nsh` CLI 与官方 Rust 模板
  （`nsh init my-app --template rust`）。
- NSH crate 版本集中在根 `Cargo.toml` 的 `[workspace.dependencies]`，与 `nsh` CLI 版本保持一致
  （当前 `0.10.0`）。升级时请同步 `nsh-core`、`nsh-base` 与所用平台后端的版本。
- 翻译格式为 nsh `Translations` 接受的 JSON（语言 → key → 文本）。纯 Cargo 构建不经过
  `nsh` CLI 的 `locales/` 打包，因此这里在 `main.rs` 中用 `Translations::from_json` 直接注入；
  增加语言时在 `translations.json` 里加对应对象即可。
