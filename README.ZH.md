<div align="center">
  <a href="https://signature4u.vercel.app/schemaui?font=satisfy&fontSize=153&speed=2.8&charSpacing=0&borderRadius=0&cardPadding=24&fill=multi&fill1=001bb7&fill2=ec4899&stroke=001bb7&stroke2=ec4899&strokeMode=multi&strokeEnabled=1&bg=transparent&bgMode=solid&bg2=1e3a8a&texture=cross&texColor=566486&texSize=30&texThickness=1&texOpacity=0.4&colors=001bb7-001bb7-001bb7-001bb7-001bb7-001bb7-ff8040-fcb53b&linkFillStroke=1" target="_blank">
    <img src="https://signature4u.vercel.app/api/sign?text=schemaui&font=satisfy&fontSize=153&speed=2.8&charSpacing=0&borderRadius=0&cardPadding=24&fill=multi&fill1=001bb7&fill2=ec4899&stroke=001bb7&stroke2=ec4899&strokeMode=multi&strokeEnabled=1&bg=transparent&bgMode=solid&bg2=1e3a8a&texture=cross&texColor=566486&texSize=30&texThickness=1&texOpacity=0.4&colors=001bb7-001bb7-001bb7-001bb7-001bb7-001bb7-ff8040-fcb53b&linkFillStroke=1" align="center"  alt="schemaui signature"/>
  </a>
</div>

[![Crates.io](https://img.shields.io/crates/v/schemaui.svg)](https://crates.io/crates/schemaui)
[![Documentation](https://docs.rs/schemaui/badge.svg)](https://docs.rs/schemaui)
[![License](https://img.shields.io/crates/l/schemaui)](https://github.com/yuniqueunic/schemaui#license)
![Crates.io Total Downloads](https://img.shields.io/crates/d/schemaui)

<!-- ![Deps.rs Crate Dependencies (latest)](https://img.shields.io/deps-rs/schemaui/latest) -->

<div align="center">
  <table>
    <tr>
      <td align="center" width="50%">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="./docs/web.mix.dark.png" />
          <img src="./docs/web.mix.png" alt="schemaui Web UI：schema 导航、表单编辑与实时 JSON 预览" width="100%" />
        </picture>
        <br /><em>Web UI — schema 树 + 表单 + 实时 JSON 预览</em>
      </td>
      <td align="center" width="50%">
        <a href="https://asciinema.org/a/7IBbhRJAUBlIQaPWSrspEgZtE" target="_blank">
          <img src="https://asciinema.org/a/7IBbhRJAUBlIQaPWSrspEgZtE.svg" width="100%" />
        </a>
        <br /><em>TUI — 终端演示（asciinema）</em>
      </td>
    </tr>
  </table>

<table>
    <tr>
      <td align="center" width="50%">
        <img src="./docs/web.controls.sliders.png" alt="滑块：整数/分数步进、带刻度" width="100%" />
        <br /><em>滑块 — 整数与分数步进、<code>x-slider-marks</code> 刻度</em>
      </td>
      <td align="center" width="50%">
        <img src="./docs/web.controls.ranges.png" alt="双柄范围滑块" width="100%" />
        <br /><em>范围滑块 — 双手柄共享一条轨道</em>
      </td>
    </tr>
    <tr>
      <td align="center" width="50%">
        <img src="./docs/web.controls.choices.png" alt="下拉、分段控件、单选组、开关" width="100%" />
        <br /><em>选项 — 下拉、分段、单选、开关</em>
      </td>
      <td align="center" width="50%">
        <img src="./docs/web.controls.appearance.png" alt="自定义取色器" width="100%" />
        <br /><em>外观 — <code>x-control: "color"</code> 自定义取色器</em>
      </td>
    </tr>
  </table>

[English](./README.md) | [中文文档](./README.ZH.md)

</div>

`schemaui` 把 JSON Schema 文档变成可交互的 **Web** 与 **TUI** 编辑器——也是 AI
agent 的结构化提问界面。浏览器路径是内嵌 SPA；终端路径由
`ratatui`、`crossterm`、`jsonschema` 驱动；两者共用同一套 schema → 表单 → 校验
流水线。

该库解析丰富的模式（嵌套部分、`$ref`、数组、键值映射、模式属性等），转换为可导航的表单树，以浏览器表单或键盘优先的
TUI 呈现，并在每次编辑后验证，确保保存前能看到完整错误列表。

<!-- AUTO-GENERATED:CLI-QUICKLINK:BEGIN -->

> CLI 可用：`schemaui-cli` 会安装 `schemaui` 可执行文件。想直接使用 CLI？跳转到
> [CLI 安装与用法](#cli-schemaui-cli)。

<!-- AUTO-GENERATED:CLI-QUICKLINK:END -->

## AI Agent 集成

`schemaui` 同时是 **AI coding agent 的交互式提问 UI**（Claude Code、
Codex、zcode 等）。Agent 进程没有 TTY,TUI 无处渲染且会永久阻塞——因此 agent
改为拉起 `schemaui web --host 0.0.0.0`,把带实时校验的浏览器表单交 给用户，并从
`.schemaui/answers/` 下的稳定 JSON 文件读取答案。

面向 agent 的 skill 在独立仓库：
**[a2ui-ask](https://github.com/YuniqueUnic/a2ui-ask)** —— _给 AI agent
一个真正的界面：把结构化问题变成浏览器表单。_ 内含 `SKILL.md`、prompt 模
板、跨平台辅助脚本（Python / Bash / PowerShell）和五个可直接运行的示例表 单。

三种安装方式任选：

```bash
# 方式一:一行安装(推荐,走 skills.sh)
npx skills add YuniqueUnic/a2ui-ask

# 方式二:直接对你的 agent 说:
#   “请帮我安装 https://github.com/YuniqueUnic/a2ui-ask 这个 skill”

# 方式三:手动 clone(全局 / 按项目)
git clone https://github.com/YuniqueUnic/a2ui-ask.git ~/.claude/skills/a2ui-ask
```

在 `a2ui-ask` 的 clone 里、且 `schemaui` 已在 PATH 上，5 分钟冒烟（打开浏
览器，阻塞直到 **Save & Exit**):

```bash
python3 scripts/ask.py \
  --schema examples/env-schema.json \
  --config examples/env-defaults.json \
  --title "部署配置确认"
```

脚本会打印 `SCHEMAUI_URL=…` 与 `SCHEMAUI_ANSWER=…`，唤醒浏览器，并把答案 写入
`.schemaui/answers/<主题>-<时间戳>.json`——agent 和用户都能事后回顾
的审计轨迹。完整接入指南见
[a2ui-ask README](https://github.com/YuniqueUnic/a2ui-ask#readme)。

## 界面一览

| 界面                | 适用场景                             | 启动方式                                                     |
| ------------------- | ------------------------------------ | ------------------------------------------------------------ |
| **Web UI**          | 浏览器编辑、AI agent、局域网任意设备 | `schemaui web -s schema.json -c config.yaml`                 |
| **库 API**          | 嵌入你的 Rust 应用                   | `schemaui::web::session`（Web）或 `SchemaUI::run`（TUI）     |
| **TUI**（CLI 默认） | 终端 / SSH / 脚本                    | `schemaui -s schema.json -c config.yaml` 或 `schemaui tui …` |

**Web UI** 与 **TUI** 演示在页首左右并放：浏览器端是 schema 树 + 表单 + 实时
JSON 预览，终端端是同一套流水线跑出的键盘优先 TUI(asciinema)。

## 功能亮点

- **AI-agent 就绪** – [a2ui-ask](https://github.com/YuniqueUnic/a2ui-ask) skill
  提供 prompt、`SKILL.md` 与辅助脚本，让 coding agent 通过 Web UI
  提结构化问题、从文件读取答案（见 [AI Agent 集成](#ai-agent-集成)）。
- **内嵌 Web UI** – 启用 `web` feature 后会打包浏览器界面，并暴露
  `schemaui::web::session` 等辅助 API，宿主应用无需重写整套栈即可提供同一体验。
- **模式保真度** –
  `draft-07`，包括`$ref`、`definitions`、`patternProperties`、枚举、数值范围以及嵌套的对象/数组。
- **部分和覆盖层** –
  顶层属性成为根标签，嵌套对象被展平为部分，复杂节点（复合体、键值集合、数组条目）打开具有自身验证器的专用覆盖层。
- **即时验证** –
  每次按键都可以触发`jsonschema::Validator`，所有错误（字段作用域 +
  全局）都被收集并一起显示。
- **可插拔的 I/O** – `io::input`可以处理
  JSON/YAML/TOML（通过功能标志），而`io::output`可以输出到标准输出和/或任何启用格式的多个文件。
- **内置 CLI** –
  `schemaui-cli`提供了与库相同的流程，包括多目标输出、stdin/内联规范和聚合诊断。

## Web UI 模式

启用 `web` feature 后，会把 `web/dist/` 下的静态资源直接嵌入
crate，并提供托管浏览器 UI 的高层 API。Web 与 TUI 共用同一套 schema/config
流水线，浏览器端是三栏体验：

1. **导航** – 多层对象的 schema 树 / 面包屑
2. **表单编辑** – required、枚举、数值、数组，以及字段级实时错误
3. **JSON 预览** – 随编辑更新的 pretty-print 文档

截图见页首（`docs/web.mix.png`）。要从 AI agent 驱动 schemaui？见
[AI Agent 集成](#ai-agent-集成)——agent 进程没有 TTY,Web UI 是唯一可用 的界面。

### CLI（最快上手）

`schemaui-cli` 默认开启 `web`。I/O 参数与 TUI 相同，仅 host/port 为 Web 专属：

```bash
# 在 127.0.0.1 上选随机空闲端口，最终 JSON 打到 stdout
schemaui web \
  --schema ./schema.json \
  --config ./defaults.json \
  --host 127.0.0.1 --port 0 \
  -o -

# 固定端口，并把结果写盘
schemaui web -s ./schema.json -c ./config.yaml -p 8787 -o ./out.json
```

| 标志            | 默认        | 含义                                   |
| --------------- | ----------- | -------------------------------------- |
| `--host` / `-l` | `127.0.0.1` | 绑定地址（`--bind` / `--listen` 别名） |
| `--port` / `-p` | `0`         | 绑定端口（`0` = 随机空闲端口）         |

浏览器内流程：改字段 → **Save** 保持会话 → **Save & Exit**（或
Exit）关闭临时服务，并把结果写到配置的 `-o` 目标。用 `-o ./out.json -o -`
可以同时写文件并打印答案。

完整 CLI 说明见 [`docs/zh/cli_usage.zh.md`](./docs/zh/cli_usage.zh.md)。

### 库（嵌入你的应用）

```rust,ignore
use std::net::IpAddr;
use std::time::{Duration, Instant};

use schemaui::SessionOutcome;
use schemaui::web::session::{
    ServeOptions,
    WebSessionBuilder,
    bind_session,
};

async fn run() -> anyhow::Result<()> {
  let schema = serde_json::json!({
      "$schema": "http://json-schema.org/draft-07/schema#",
      "type": "object",
      "properties": {
          "host": {"type": "string", "default": "127.0.0.1"},
          "port": {"type": "integer", "default": 8080}
      },
      "required": ["host", "port"]
  });

  let config = WebSessionBuilder::new(schema)
      .with_title("Service Config")
      // 可选：10 分钟内无人作答就自动结束会话
      .with_deadline(Some(Instant::now() + Duration::from_secs(600)))
      .build()?;
  let addr = ServeOptions::new(IpAddr::from([127, 0, 0, 1]), 0).socket_addr();
  let session = bind_session(config, addr).await?;
  println!("visit http://{}/", session.local_addr());

  match session.run().await? {
      SessionOutcome::Completed(value) => {
          println!("final JSON: {}", serde_json::to_string_pretty(&value)?);
      }
      SessionOutcome::Cancelled => eprintln!("session cancelled"),
      SessionOutcome::TimedOut => {
          eprintln!("session timed out; nothing was saved");
      }
  }
  Ok(())
}
```

`bind_session` / `serve_session` 会拉起 Axum，暴露带版本号的 `/api/v1/*`
约定（会话引导、validate、preview、save、exit——详见下方
[可插拔前端与主题](#可插拔前端与主题)）以及内嵌静态资源。若要挂进现有 HTTP
栈，可复用 `session_router` / `WebSessionBuilder`。官方 CLI 的 `schemaui web …`
只是这些 API 的薄封装。

架构说明：[`docs/en/web-ui-architecture-and-refactor-spec.md`](./docs/en/web-ui-architecture-and-refactor-spec.md)。

### 可插拔前端与主题

Web 会话在 `/api/v1/*` 上暴露一套带版本号、与框架无关的 HTTP 约定：
会话引导（`GET /session`、`GET /schema`）、`POST /validate`、
`POST /preview`、`POST /save`、`POST /exit`，配置了主题时还有
`GET /theme.css`。内置的 React SPA 只是这套约定的参考客户端，并非唯一实现：

```bash
# 通过覆盖设计 token 来给内置 UI 换肤
schemaui web -s schema.json --web-theme examples/themes/midnight.css

# 把前端整个换成你自己的、包含 index.html 的目录
schemaui web -s schema.json --frontend examples/frontend
```

`examples/frontend/` 是一个不需要构建、不依赖任何框架的 `index.html`，它通过
`/api/v1/*` 驱动一个真实会话——证明这套约定能被任何技术栈使用，
而不只是内置的那一套。`examples/themes/midnight.css` 是一份完整可用的
`--web-theme` 示例；两者都受契约测试覆盖（`src/tests/web/theme_tests.rs`）。

开发期间，把 `web/ui` 的 Vite 开发服务器指向一个固定端口跑起来的真实会话，
而不是内嵌构建——无需 CORS 层，`vite.config.ts` 会把 `/api/*` 代理到
`http://127.0.0.1:8787`：

```bash
schemaui web -s schema.json -p 8787 &   # 终端一
cd web/ui && pnpm dev                   # 终端二；改动会针对它热更新
```

设计记录：[`docs/en/web-v1-theming-and-wasm.md`](./docs/en/web-v1-theming-and-wasm.md)。

## WebAssembly、Playground 与 Edge API

`schemaui-wasm` 把同一套 schema → UiAst → 校验 → 渲染 的流水线编译到
WebAssembly，因此它可以完全不依赖服务器运行——在静态站点里、在非 Rust
宿主里，或是在边缘 worker 上。五个导出与 HTTP 约定逐字节对齐（
`src/tests/web/wasm_parity_tests.rs` 里的共享测试夹具会断言两者一致）：
`buildUiAst`、`validate`、`render`、`schemaWithDefaults`、
`schemaFromData`，再加上用于接受 JSON/YAML/TOML 输入的 `parseDocument`
——毕竟这里没有服务器能预先帮你解析格式。

```sh
just build-wasm         # -> schemaui-wasm/pkg（wasm-bindgen "web" target）
just build-playground   # -> web/playground-dist（静态产物，无需服务器）
```

**Playground。** 就是 CLI 附带的那套 React SPA，只是把它接到 `WasmBackend`
传输层而不是 HTTP 传输层——一套前端，两种后端，这样约定里的任何缺口都会 表现为
Playground 做不到的事，而不是被悄悄漏掉。在 `web/ui/src/playground/`
粘贴或拖入一份 schema，完全在客户端把生成的表单
填完并导出结果——没有任何网络请求离开这个标签页。通过
`.github/workflows/deploy-playground.yml` 在每次推送到 `main` 时部署到 GitHub
Pages。

**Edge API。** `edge/` 是基于同一份 wasm 产物的无状态 Cloudflare
Worker，服务那些想通过 HTTP 使用这套约定、但不想依赖 Rust 或自己加载 wasm
的调用方——传入 schema，返回 UiAst / 校验结果 / 渲染后的文档，没有会话也
没有存储。用 `just deploy-edge` 部署（需要 `CLOUDFLARE_API_TOKEN` /
`CLOUDFLARE_ACCOUNT_ID`）；`.github/workflows/deploy-edge.yml` 会在推送到 `main`
且配置好这两个密钥后做同样的事——密钥没配置时它会
明确失败，而不是悄悄什么都不做。

带存储、可分享的托管会话目前是明确的非目标——原因见设计记录里的 "Rejected" 一节。

设计记录：[`docs/en/decisions/0005-wasm-core-and-hosting.md`](./docs/en/decisions/0005-wasm-core-and-hosting.md)。

## Config Schema 自动检测

当你只传 `--config` 而不显式传 `--schema` 时，`schemaui-cli`
现在会按以下优先级解析 schema：

1. 显式 `--schema`
2. 配置文件内声明的 schema
3. `schema_from_data_value` 自动推断

支持的声明形式：

- **JSON**：根级 `$schema`
- **TOML**：`#:schema ./schema.json`
- **YAML**：`# yaml-language-server: $schema=...`
- **YAML fallback**：`# @schema ...`

本地与远程 schema 都支持。相对本地路径会按配置文件所在目录解析；如果配置来自
stdin/内联文本，则回退到当前工作目录。对于 JSON 配置，根级 `$schema`
只作为元数据使用，会在内存中的 defaults
里剥离，避免编辑器提示字段污染最终校验与输出。

远程 `http(s)` schema 加载只存在于 `schemaui-cli`，并且 CLI 默认开启
`remote-schema` feature；如果你希望二进制只保留本地能力，可以关闭它。 `schemaui`
这个库默认不会开启任何远程 schema 加载能力。

两者的默认 feature 按使用场景刻意分开：

- `schemaui-cli` 默认开启 `full + completion + remote-schema`：JSON/YAML/TOML、
  带图片预览的 TUI、Web、Mermaid、Shell 补全与远程 schema 加载。
  `--no-default-features --features full` 保留完整本地 UI，不引入补全或远程
  schema 加载。
- `schemaui` 作为库默认开 `tui + json`，这样保留最基础的 JSON
  能力，同时不默认引入 Web 与联网相关能力。
- `json`、`yaml`、`toml` 都是真正落在代码路径上的 feature
  gate；三者不能全关，否则会直接给出清晰的编译期错误。

参考：

- JSON Schema
  `$schema`：<https://json-schema.org/understanding-json-schema/reference/schema>
- Taplo `#:schema`
  指令：<https://taplo.tamasfe.dev/configuration/directives.html>
- YAML language server
  modeline：<https://github.com/redhat-developer/yaml-language-server>

## 快速开始

```toml
[dependencies]
schemaui = "0.18.0"
serde_json = "1"
```

```rust
use anyhow::Result;
use schemaui::prelude::*;
use serde_json::json;

fn main() -> Result<()> {
    let schema = json!({
        "$schema": "http://json-schema.org/draft-07/schema# ",
        "title": "服务运行时",
        "type": "object",
        "properties": {
            "metadata": {
                "type": "object",
                "properties": {
                    "serviceName": {"type": "string"},
                    "environment": {
                        "type": "string",
                        "enum": ["dev", "staging", "prod"]
                    }
                },
                "required": ["serviceName"]
            },
            "runtime": {
                "type": "object",
                "properties": {
                    "http": {
                        "type": "object",
                        "properties": {
                            "host": {"type": "string", "default": "0.0.0.0"},
                            "port": {"type": "integer", "minimum": 1024, "maximum": 65535}
                        }
                    }
                }
            }
        },
        "required": ["metadata", "runtime"]
    });

    let config = serde_json::json!({
        "metadata": { "name": "demo-service" },
        "runtime": { "http": { "host": "127.0.0.1", "port": 8080 } }
    });

    let value = SchemaUI::new(config)
        .with_schema(schema)
        .with_title("SchemaUI 演示")
        .with_description("基于现有配置和校验 schema 进行编辑")
        .run(FrontendOptions::Tui(UiOptions::default()))?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}
```

## 公共 API 入口

在作为库集成 schemaui 时，主要的入口包括：

- **高层运行入口**：`SchemaUI`、`DocumentInput`、`FrontendOptions`、
  `ServeOptions`、`UiOptions`
- **TUI 运行时**：`crate::tui::session::TuiFrontend`（适合通过
  `SchemaUI::run_with_frontend` 注入自定义前端）
- **TUI 状态**：`crate::tui::state::*`（例如
  `FormState`、`FormCommand`、`FormEngine`、`SectionState` 等）
- **Schema 后端**：`crate::ui_ast::build_ui_ast` 配合
  `crate::tui::model::form_schema_from_ui_ast`（先生成规范 UI AST，再派生
  `FormSchema`）

## 架构快照

```
┌─────────────┐   解析/合并     ┌──────────────┐   布局+类型          ┌───────────────┐
│ io::input   ├────────────────▶│ schema       ├────────────────────▶│ tui::state    │
└─────────────┘                 │ (loader/     │                     │ (FormState,   │
                                │ resolver/    │                     │ sections,     │
┌─────────────┐   输出值        │ build_form_  │   FormSchema        │ reducers)     │
│ io::output  ◀─────────────────┴────pipeline──┘                     └────────┬──────┘
└─────────────┘                                             焦点/编辑          │
                                                                               │
                                                                        ┌──────▼──────────┐
                                                                        │ tui::app::runtime │
                                                                        │ (输入路由器,      │
                                                                        │ 覆盖层, 状态)    │
                                                                        └──────┬──────────┘
                                                                               │ 绘制
                                                                        ┌──────▼──────────┐
                                                                        │ tui::view::*    │
                                                                        │ (ratatui 视图)  │
                                                                        └─────────────────┘
```

此布局反映了`src/`下的实际模块，便于将任何代码更改映射到其架构责任。

## 输入与输出设计

- `io::input::parse_document_str`将
  JSON/YAML/TOML（通过`serde_json`、`serde-saphyr`、`toml`）转换为`serde_json::Value`。功能标志（`json`、`yaml`、`toml`）不仅控制依赖项，也会真实控制`DocumentFormat`的解析与探测路径。
- `schema_from_data_value/str`从活动配置中推断模式，注入草稿 -07
  元数据和默认值，以便 UI 加载现有值。
- `schema_with_defaults`将规范模式与用户数据合并，通过`properties`、`patternProperties`、`additionalProperties`、`dependencies`、`dependentSchemas`、数组和`$ref`目标传播默认值，而不修改原始树。
- `io::output::OutputOptions`封装了序列化格式、美观/紧凑切换以及`OutputDestination::{Stdout, File}`的向量。支持多个目标；冲突在输出前被捕获。
- `OutputOptions::render` 负责把最终的 `serde_json::Value` 渲染成 JSON/YAML/TOML
  文本，`OutputOptions::write` 则在 `SchemaUI::run*` 返回后显式输出到 stdout /
  文件。

## JSON Schema → TUI 映射

`build_ui_ast` 先把解析后的模式规范化为 UI AST，再由 `form_schema_from_ui_ast`
将每个子树映射为 `FormSection`/`FieldSchema`：

| 模式功能                                                     | 结果控件                                              |
| ------------------------------------------------------------ | ----------------------------------------------------- |
| `type: string`, `integer`, `number`                          | 带有数值保护的内联文本编辑器                          |
| `type: boolean`                                              | 切换/复选框                                           |
| `enum`                                                       | 弹出选择器（单选或多选用于数组枚举）                  |
| 数组                                                         | 内联列表摘要 + 每个项目的覆盖层编辑器                 |
| `patternProperties`, `propertyNames`, `additionalProperties` | 带有模式支持验证的键值编辑器                          |
| `$ref`, `definitions`                                        | 在布局前解析；被视为内联模式                          |
| `oneOf` / `anyOf`                                            | 变体选择器 + 独立草稿；anyOf 各视图编辑同一个 JSON 值 |

根对象生成标签；嵌套对象成为带有面包屑标题的部分。每个字段记录其 JSON
指针（例如`/runtime/http/port`），以便焦点管理和验证可以精确映射错误。

### 终端控件与富内容

字段的 `x-content` 和单选、下拉选项的 `x-options[].content` 都可使用
`{"type":"image","src":"./chart.png","alt":"过去一周的延迟变化"}`。网页支持缩略图、悬停放大和全屏查看。终端按
Ctrl+P 打开图片，源码模式显示说明和路径。相对路径从 schema
文件所在目录解析，可用 `--asset-root` 指定读取范围。远程 HTTPS 图片需显式传入
`--allow-remote-images`。导出的网页快照内嵌图片，可离线打开。[图片格式与限制](docs/en/control-hints.md#x-content)

TUI 与 Web 消费同一份强类型 UI AST 展示提示：

- `x-control: "textarea"` 和 `"mermaid"`：Enter 换行，Up/Down 在文本行间移动，
  Home/End 跳到行首/行尾，Ctrl+Home/End 跳到全文首尾。Tab/BackTab 离开字段；
  bracketed paste 整块粘贴可一次撤销。
- `select`、`radio`、`segmented` 保留枚举真实值与选项标签；`switch`、`checkbox`
  编辑布尔值。`slider` 按 minimum/maximum/multipleOf 步进，Shift 快速步进。
  `range` 用 Up/Down 选择端点、Left/Right 步进，也可输入精确数值。颜色字段保留
  CSS 源码，十六进制颜色另外显示终端色块。
- `x-visible-when` 只控制字段和分区显示，不删除数据，也不豁免 schema 校验。
  保存会保留未编辑的缺失值、null、空集合与未知属性；新对象条目只初始化必填字段，
  不会凭空写入未编辑的可选字段。取消覆盖层只丢弃草稿。可空布尔字段可用
  Delete/Backspace 恢复 null；可空数值字段清空输入后同样恢复 null。
- Ctrl+P 查看节点/分区内容、当前 Mermaid 文本或已选枚举选项内容。
  在弹出选择器内会预览高亮选项，不会先提交选择。`s` 切换源码；`n`/`p` 或
  Tab/BackTab 切换内容。图片预览用方向键或 `hjkl` 平移，`i`/`=` 放大，`o`/`-`
  缩小，`f` 适应窗口并居中。PageUp/PageDown 翻页，Home/End
  跳到图片两端或源码首尾；`?` 或 Ctrl+H 打开可滚动的完整帮助。Esc
  返回原编辑器或选择器；查看图片或源码时仍显示会话倒计时。

库的可选 `tui-images` feature 使用 `resvg` 与 `ratatui-image`，把安全 SVG 渲染成
**原生像素图片**；另加 `mermaid` 可预览图表。Kitty/Ghostty 使用 Kitty 协议，
iTerm2/WezTerm/Rio 使用 iTerm2 协议，可识别的 foot/mlterm 使用
Sixel；不再使用低分辨率半块字符图。预览默认
**Fit**，整图水平、垂直居中；放大后可双向滚动。缩放按终端字符格的实际像素
重新栅格化可见区域，不放大低分辨率缩略图。SVG 和 Mermaid
统一使用浅色画布，Mermaid 选用浅色配色。

SVG 准备、系统字体加载、栅格化与编码由会话拥有的单个后台 worker
执行，只保留最新待处理图片请求。
按键仍按原顺序处理，包括首次尺寸就绪前的操作；源码、帮助和关闭会取消过期图片工作，不等待整张图完成。
已经开始的单次依赖库调用与终端 payload 写入仍不能抢占。

自动模式保守读取终端环境提示及窗口报告的像素尺寸，不查询
stdin、不吞按键、不调用外部图片程序，也不修改 tmux
设置。终端提示未知/冲突、无法获取准确字符格像素、`TERM=dumb`、Markdown
或缺少所需 feature 时明确显示源码，不再拿模糊字符图充当预览；源码始终可查看。
已知终端确实支持时，可用 `--image-protocol kitty|iterm2|sixel`
显式选择；终端未报告像素尺寸时，用 `--image-cell-size WIDTHxHEIGHT`
提供实际字符格像素。`--image-protocol source` 关闭图片。Multiplexer
内自动模式显示源码；显式 Kitty/iTerm2 透传要求用户现有 tmux 已正确配置，screen
和 Sixel-through-tmux 仍显示源码。

保守的 128 MiB
工作集估算分别核对渲染与编码峰值。必要时缩小可见区域，而不是降低原生像素密度：
手动缩放比例不变，Fit 仍显示整图。无法安全预览或不支持的 SVG
特性明确显示错误及源码，不会假报成功。该估算不是进程内存硬上限。Kitty 使用无损
zlib，iTerm2 使用 PNG，Sixel 有调色与量化；不加载 SVG 外部图片。
协议选择与几何限制见
[示例说明](examples/tui-showcase/README.md#图片能力与源码降级)。

`tui-images` 使用
[schemaui-resvg 0.50.1](https://crates.io/crates/schemaui-resvg/0.50.1)，
包含上游的嵌套图层裁剪修复和可见区域内存优化
（[#1238](https://github.com/linebender/resvg/pull/1238)、[#1239](https://github.com/linebender/resvg/pull/1239)）。

```bash
# 库：轻量 TUI，自带源码查看器
cargo add schemaui --no-default-features --features tui,json
# 库：SVG 与 Mermaid 预览
cargo add schemaui --no-default-features --features tui-images,json,mermaid
# CLI：完整本地 UI（默认 CLI 构建另含 remote-schema/completion）
mbx build -p schemaui-cli --no-default-features --features full
```

可直接运行的综合示例见
[examples/tui-showcase](examples/tui-showcase/README.md)：包含初始配置、自包含
SVG、Mermaid、控件、条件显示和嵌套草稿，以及不覆盖示例文件的启动命令与按键路线。

TUI 绘制到 **stderr**，该输出必须连接 TTY；stdout 保留给机器可读结果。
例如在交互终端执行 `schemaui -s schema.json -c config.json -o - > result.json`。
Unix 下支持先用 `-c -` 读取管道配置，再从控制终端接收键盘输入。退出时恢复 raw
mode、备用屏幕与 bracketed paste。

预编译 UI artifact bundle 现使用 **格式 2** 以携带展示提示。
旧产物需用当前生成器重新生成；不支持的版本会明确提示重生成，不会静默丢失控件。

## 验证生命周期

- `jsonschema::validator_for`在`SchemaUI::run`开始时编译完整模式一次。
- 每次编辑都会触发`FormCommand::FieldEdited`。`FormEngine`通过`FormState::try_build_value`重建当前文档，运行验证器，并将错误反馈到`FieldState`或全局状态行。
- 覆盖层（复合变体、键值映射、列表条目）会根据当前正在编辑的子模式启动自己的验证器，因此问题会在离开覆盖层之前浮出水面。

```
┌─────────────┐ 解析模式   ┌───────────────────────────────┐ 膨胀状态        ┌────────────┐
│ SchemaUI::run├──────────▶│ form_schema_from_ui_ast       ├───────────────▶│ FormState  │
└─────┬───────┘            │ (tui::model::FormSchema)      │                 └──────┬─────┘
      │ validator_for()    └───────────────────────────────┘           编辑         │
      │                                                        ┌──────▼─────────┐
      └────────────────────────────────────────────────────── ▶│ app::runtime   │
                                                               │ (状态, 输入)   │
                                                               └──────┬─────────┘
                                                                      │ FormCommand
                                                               ┌──────▼──────────┐
                                                               │ FormEngine      │
                                                               │ + jsonschema    │
                                                               └─────────────────┘
```

`App`是`FormState`的唯一所有者；即使是覆盖层编辑也会通过`FormEngine`流动，以保持验证规则集中。

## TUI 构建块与快捷键

- **快捷键** – `keymap/`
  按上下文保存按键、命令和帮助文字。主表单和嵌套编辑器共用编译后的键表。
- **根标签与部分** –
  焦点通过`Ctrl+J / Ctrl+L`（根）和`Ctrl+Tab / Ctrl+Shift+Tab`（部分）循环。普通`Tab`/`Shift+Tab`在各个字段之间移动。
- **字段** –
  渲染标签、描述和内联错误消息。枚举/复合字段显示当前选择；数组总结长度和选定条目。
- **弹出窗口与覆盖层** – 按下`Enter`键打开枚举/oneOf
  选择器的弹出窗口；`Ctrl+E`打开复合编辑器的全屏覆盖层。覆盖层暴露集合快捷键（`Ctrl+N`、`Ctrl+D`、`Ctrl+←/→`、`Ctrl+↑/↓`）以及`Ctrl+S`提交。
- **状态与帮助** –
  页脚突出显示脏状态、未解决的验证错误和上下文感知帮助文本。当自动验证启用时，每次编辑都会立即更新这些计数器。

### 自动生成的快捷键参考

<!-- AUTO-GENERATED:SHORTCUTS:BEGIN -->

#### 默认上下文

| 快捷键              | 动作                                  | 类型   |
| ------------------- | ------------------------------------- | ------ |
| `Tab` / `Down`      | 下一个字段                            | `命令` |
| `BackTab` / `Up`    | 上一个字段                            | `命令` |
| `Ctrl+Tab`          | 下一个分区                            | `命令` |
| `Ctrl+Shift+Tab`    | 上一个分区                            | `命令` |
| `Ctrl+L`            | 下一个根标签                          | `命令` |
| `Ctrl+J`            | 上一个根标签                          | `命令` |
| `Enter`             | 打开弹窗 / 应用选择                   | `命令` |
| `Ctrl+E`            | 打开复合编辑器                        | `命令` |
| `Ctrl+S`            | 保存并验证（覆盖层保持打开）          | `命令` |
| `Ctrl+Q`            | 保存并退出                            | `命令` |
| `Ctrl+C`            | 不保存退出                            | `命令` |
| `Esc`               | 取消 / 清除状态（覆盖层：弹出当前层） | `命令` |
| `Ctrl+?` / `Ctrl+H` | 显示帮助与错误摘要                    | `命令` |
| `Ctrl+P`            | 查看字段 / 选项富内容                 | `命令` |

#### 集合上下文

| 快捷键              | 动作                  | 类型   |
| ------------------- | --------------------- | ------ |
| `Ctrl+N`            | 添加条目              | `命令` |
| `Ctrl+D`            | 删除条目              | `命令` |
| `Ctrl+Left`         | 选择上一个条目        | `命令` |
| `Ctrl+Right`        | 选择下一个条目        | `命令` |
| `Ctrl+Up`           | 条目上移              | `命令` |
| `Ctrl+Down`         | 条目下移              | `命令` |
| `Ctrl+E`            | 打开复合编辑器        | `命令` |
| `Ctrl+?` / `Ctrl+H` | 显示帮助与错误摘要    | `命令` |
| `Ctrl+P`            | 查看字段 / 选项富内容 | `命令` |

#### 覆盖层上下文

| 快捷键              | 动作                         | 类型   |
| ------------------- | ---------------------------- | ------ |
| `Ctrl+N`            | 添加条目                     | `命令` |
| `Ctrl+D`            | 删除条目                     | `命令` |
| `Ctrl+Left`         | 选择上一个条目               | `命令` |
| `Ctrl+Right`        | 选择下一个条目               | `命令` |
| `Ctrl+Up`           | 条目上移                     | `命令` |
| `Ctrl+Down`         | 条目下移                     | `命令` |
| `Tab` / `Down`      | 下一个字段                   | `命令` |
| `BackTab` / `Up`    | 上一个字段                   | `命令` |
| `Ctrl+S`            | 保存并验证（覆盖层保持打开） | `命令` |
| `Ctrl+C`            | 不保存退出                   | `命令` |
| `Ctrl+?` / `Ctrl+H` | 显示帮助与错误摘要           | `命令` |
| `Ctrl+P`            | 查看字段 / 选项富内容        | `命令` |
| `Esc`               | 关闭当前编辑器               | `命令` |

#### 嵌套编辑器条目标签

| 快捷键  | 动作         | 类型   |
| ------- | ------------ | ------ |
| `Enter` | 聚焦所选条目 | `命令` |
| `Left`  | 选择上一条目 | `命令` |
| `Right` | 选择下一条目 | `命令` |

#### 弹窗上下文

| 快捷键   | 动作                  | 类型   |
| -------- | --------------------- | ------ |
| `Ctrl+P` | 查看字段 / 选项富内容 | `命令` |
| `Esc`    | 关闭弹窗              | `命令` |
| `Up`     | 选择上一个弹窗选项    | `命令` |
| `Down`   | 选择下一个弹窗选项    | `命令` |
| `Space`  | 切换弹窗选项          | `命令` |
| `Enter`  | 应用弹窗选择          | `命令` |

#### 帮助上下文

| 快捷键                      | 动作           | 类型   |
| --------------------------- | -------------- | ------ |
| `Esc` / `Ctrl+H` / `Ctrl+?` | 关闭帮助       | `命令` |
| `Tab`                       | 下一页错误     | `命令` |
| `BackTab`                   | 上一页错误     | `命令` |
| `Up` / `k`                  | 快捷键向上滚动 | `命令` |
| `Down` / `j`                | 快捷键向下滚动 | `命令` |
| `PageUp`                    | 快捷键上翻页   | `命令` |
| `PageDown`                  | 快捷键下翻页   | `命令` |
| `Home`                      | 快捷键跳到顶部 | `命令` |
| `End`                       | 快捷键跳到底部 | `命令` |
| `h`                         | 错误文本左滚   | `命令` |
| `l`                         | 错误文本右滚   | `命令` |

#### 富内容查看器上下文

| 快捷键           | 动作                  | 类型   |
| ---------------- | --------------------- | ------ |
| `Esc` / `Ctrl+P` | 关闭富内容查看器      | `命令` |
| `?` / `Ctrl+H`   | 查看完整图片快捷键    | `命令` |
| `s`              | 切换预览 / 源码       | `命令` |
| `n` / `Tab`      | 下一项富内容          | `命令` |
| `p` / `BackTab`  | 上一项富内容          | `命令` |
| `Up` / `k`       | 图片 / 源码向上滚动   | `命令` |
| `Down` / `j`     | 图片 / 源码向下滚动   | `命令` |
| `Left` / `h`     | 图片向左滚动          | `命令` |
| `Right` / `l`    | 图片向右滚动          | `命令` |
| `i` / `=`        | 放大图片              | `命令` |
| `o` / `-`        | 缩小图片              | `命令` |
| `f`              | 适应窗口并居中图片    | `命令` |
| `PageUp`         | 图片 / 源码上翻页     | `命令` |
| `PageDown`       | 图片 / 源码下翻页     | `命令` |
| `Home`           | 图片左上角 / 源码开头 | `命令` |
| `End`            | 图片右下角 / 源码结尾 | `命令` |

#### 文本字段上下文

| 快捷键      | 动作           | 类型       |
| ----------- | -------------- | ---------- |
| `Left`      | 光标左移       | `局部编辑` |
| `Right`     | 光标右移       | `局部编辑` |
| `Home`      | 跳到行首       | `局部编辑` |
| `End`       | 跳到行尾       | `局部编辑` |
| `Backspace` | 删除前一个字符 | `局部编辑` |
| `Delete`    | 删除后一个字符 | `局部编辑` |
| `Ctrl+W`    | 删除前一个单词 | `局部编辑` |
| `Ctrl+Z`    | 撤销文本编辑   | `局部编辑` |
| `Ctrl+Y`    | 重做文本编辑   | `局部编辑` |
| `Ctrl+Home` | 移至缓冲区开头 | `局部编辑` |
| `Ctrl+End`  | 移至缓冲区末尾 | `局部编辑` |

#### 多行字段上下文

| 快捷键                  | 动作         | 类型       |
| ----------------------- | ------------ | ---------- |
| `Enter` / `Shift+Enter` | 插入换行     | `局部编辑` |
| `Up` / `Shift+Up`       | 移到上一行   | `局部编辑` |
| `Down` / `Shift+Down`   | 移到下一行   | `局部编辑` |
| `Ctrl+Home`             | 跳到文本开头 | `局部编辑` |
| `Ctrl+End`              | 跳到文本结尾 | `局部编辑` |

#### 数值字段上下文

| 快捷键        | 动作           | 类型       |
| ------------- | -------------- | ---------- |
| `Left`        | 数值减一步     | `局部编辑` |
| `Right`       | 数值加一步     | `局部编辑` |
| `Shift+Left`  | 数值快速减一步 | `局部编辑` |
| `Shift+Right` | 数值快速加一步 | `局部编辑` |
| `Backspace`   | 删除前一个字符 | `局部编辑` |
| `Delete`      | 删除后一个字符 | `局部编辑` |
| `Ctrl+Z`      | 撤销数值编辑   | `局部编辑` |
| `Ctrl+Y`      | 重做数值编辑   | `局部编辑` |

#### 区间字段上下文

| 快捷键                | 动作                   | 类型       |
| --------------------- | ---------------------- | ---------- |
| `Up` / `Shift+Up`     | 聚焦下界               | `局部编辑` |
| `Down` / `Shift+Down` | 聚焦上界               | `局部编辑` |
| `Left`                | 减小当前端点           | `局部编辑` |
| `Right`               | 增大当前端点           | `局部编辑` |
| `Shift+Left`          | 减小当前端点（大步长） | `局部编辑` |
| `Shift+Right`         | 增大当前端点（大步长） | `局部编辑` |

#### 布尔字段上下文

| 快捷键                     | 动作                | 类型       |
| -------------------------- | ------------------- | ---------- |
| `Space` / `Left` / `Right` | 切换布尔值          | `局部编辑` |
| `Backspace` / `Delete`     | 清空可空布尔值      | `局部编辑` |
| `Enter`                    | 打开弹窗 / 应用选择 | `命令`     |

#### 枚举字段上下文

| 快捷键           | 动作                | 类型       |
| ---------------- | ------------------- | ---------- |
| `Enter`          | 打开弹窗 / 应用选择 | `命令`     |
| `Up` / `Left`    | 上一个枚举选项      | `局部编辑` |
| `Down` / `Right` | 下一个枚举选项      | `局部编辑` |

#### 多选字段上下文

| 快捷键  | 动作                | 类型   |
| ------- | ------------------- | ------ |
| `Enter` | 打开弹窗 / 应用选择 | `命令` |

#### 复合字段上下文

| 快捷键  | 动作                | 类型       |
| ------- | ------------------- | ---------- |
| `Left`  | 上一个复合变体      | `局部编辑` |
| `Right` | 下一个复合变体      | `局部编辑` |
| `Enter` | 打开弹窗 / 应用选择 | `命令`     |

#### 数组缓冲字段上下文

| 快捷键      | 动作                   | 类型       |
| ----------- | ---------------------- | ---------- |
| `Backspace` | 删除前一个数组缓冲字符 | `局部编辑` |
| `Delete`    | 清空数组缓冲           | `局部编辑` |

<!-- AUTO-GENERATED:SHORTCUTS:END -->

### 快捷键系统

运行 `schemaui tui --schema form.json --keymap keys.json` 可载入扁平 JSON
键表。每条绑定声明标识、帮助文字、上下文、组合键和动作。以下示例把复选框切换绑定到
Ctrl+G。

```json
[
  {
    "id": "review.toggle",
    "description": "切换归档标记",
    "contexts": ["boolean"],
    "combos": ["Ctrl+G"],
    "action": { "kind": "toggleCheckbox" }
  }
]
```

自定义文件会替换编辑器和弹层的绑定，需要保留的保存、退出和帮助命令应一并写入。Rust
程序可通过 `UiOptions::builtin_keymap_json()` 取得完整默认键表，修改后调用
`with_keymap_json`。项目内的 `keymap/`
按场景存放默认绑定。部分配置文件会继承字段编辑、关闭嵌套编辑器和条目导航的默认键。沿用默认
ID 会替换整行；用新 ID
绑定同一编辑动作，只替换所列场景里的原键。同一场景内，两条可执行绑定不能共用快捷键。要改派原键，可沿用原行
ID。不同场景可以共用一个键。

旧版平面文件使用 `"dispatch":false` 和 `"kind":"none"`
记录字段编辑。加载器按完整 ID 恢复已知动作，其他说明行保留在帮助中。显式命令带
`"dispatch":false` 时停用。旧文件把 Escape
同时列为主编辑器和嵌套编辑器的状态重置键时，Escape 在嵌套编辑器里仍然关闭该层。

字段绑定优先，多选项枚举的上下键切换选项，Tab
移到下一个字段。条目标签、弹窗、帮助和内容查看器使用各自的绑定。普通字符和整段粘贴进入当前字段。

Rust 宿主通过 `UiOptions::with_host_command` 注册同步处理函数，再用
`{"kind":"host","name":"host:toggleArchived"}`
绑定。函数收到当前编辑器文档中焦点字段的 JSON Pointer 和可选值。字段缺失时传入
`None`，显式 JSON null 传入 `Some(Value::Null)`。返回
`CommandOutcome::Unchanged` 保持原值，`Replace(value)`
替换当前字段，`Reject(message)`
显示原因并保留编辑缓冲区。字段含有未完成的输入时，编辑器会提示用户修正输入后再执行命令。条目标签和空表单会提示命令需要焦点字段。替换值须能通过字段和文档校验。可空字段可以设为
JSON null。此接口不支持移除属性。处理函数触发可展开的 panic
时，编辑器保留原值、显示错误并继续运行。使用 `panic = "abort"` 编译的 Rust
程序会在 panic 时终止。CLI 可绑定内置命令，Rust 宿主可注册自定义处理函数。

自定义名以 `host:` 和一个 ASCII
字母开头，后续可用字母、数字、句点、下划线和连字符。重复注册、非法名称或未知引用会在打开终端前报错。运行
`cargo run --example host_command`
可体验完整示例。[Rust 示例](examples/host_command.rs)

## 运行时层

| 层           | 模块 (s)                                                      | 责任                                                           |
| ------------ | ------------------------------------------------------------- | -------------------------------------------------------------- |
| 摄取         | `io::input`, `schema::loader`, `schema::resolver`             | 解析 JSON/TOML/YAML，解析`$ref`，并规范化元数据。              |
| 布局类型     | `ui_ast::build_ui_ast`, `tui::model::form_schema_from_ui_ast` | 从规范 UI AST 生成 `FormSchema`（根/部分/字段）。              |
| 表单状态     | `tui::state::{form_state, section, field}`                    | 跟踪焦点、指针、脏标志、强制转换和错误。                       |
| 命令与简化器 | `tui::state::{actions, reducers}`, `tui::app::validation`     | 定义 `FormCommand`，突变状态，并路由验证结果。                 |
| 运行时控制器 | `tui::app::{runtime, overlay, popup, status, keymap}`         | 事件循环，输入路由器分发，覆盖层生命周期，帮助文本，状态更新。 |
| 呈现         | `tui::view` 和 `tui::view::components::*`                     | 通过 `ratatui` 呈现标签、字段列表、弹出窗口、覆盖层和页脚。    |

每个模块保持在约 600 行代码以下（硬上限 800），以尊重 KISS
原则并使重构易于管理。

## CLI (`schemaui-cli`)

<!-- AUTO-GENERATED:CLI-INSTALL:BEGIN -->

### 安装

安装后的实际可执行文件名始终是 `schemaui`，所以常规入口仍然是
`schemaui -c ./config.json`。

选择下面任意一种支持的分发方式：

#### Cargo（`cargo install`）

使用 Cargo 从 crates.io 编译安装。

```bash
cargo install schemaui-cli
```

#### Cargo binstall

通过 cargo-binstall 拉取预构建的 GitHub release 二进制。

```bash
cargo binstall schemaui-cli
```

#### Homebrew

在 macOS 或 Linux 上通过仓库 tap 安装。

```bash
brew install YuniqueUnic/schemaui/schemaui
```

#### Scoop

在 Windows 上通过仓库内维护的 Scoop manifest 安装。

```bash
scoop install https://raw.githubusercontent.com/YuniqueUnic/schemaui/main/packaging/scoop/schemaui-cli.json
```

#### 直接下载

从 `https://github.com/YuniqueUnic/schemaui/releases/latest`
下载对应平台压缩包，解压 `schemaui` / `schemaui.exe` 后放到 `PATH` 中。

#### WinGet

社区仓库收录版本后，可以按包 ID 安装。安装待审核的版本时，先在管理员终端运行一次
`winget settings --enable LocalManifestFiles`，再对 `packaging/winget`
中对应版本的目录运行 `winget install --manifest <dir>`。

```bash
winget install --id YuniqueUnic.schemaui-cli --exact --source winget
```

<!-- AUTO-GENERATED:CLI-INSTALL:END -->

### 模式（子命令）

安装后的可执行文件名是 `schemaui`。省略模式子命令时默认进入 **TUI**。显式模式：

| 命令                          | 用途                                         |
| ----------------------------- | -------------------------------------------- |
| `schemaui web`                | 交互式浏览器编辑器（内嵌临时 HTTP 服务）     |
| `schemaui` / `schemaui tui`   | 交互式终端编辑器（默认）                     |
| `schemaui web-snapshot`       | 预计算 Web session 快照 JSON/TS（不启动 UI） |
| `schemaui tui-snapshot`       | 预计算 TUI FormSchema/布局产物（不启动 UI）  |
| `schemaui completion <shell>` | Shell 补全（需 `completion` feature）        |
| `schemaui record-dir`         | 打印工作区记录目录，不创建目录               |

用 `-o record:deploy` 保存本次提交的表单，用
`--schema record:deploy --config record:deploy`
取回问题并预填上次的答案。`schemaui record-dir`
打印当前工作区的记录目录，`SCHEMAUI_HOME`
可指定总目录。[工作区记录](docs/zh/cli_usage.zh.md#工作区记录)。

```bash
# Web UI（详见上方 Web UI 模式）
schemaui web --schema ./schema.json --config ./defaults.yaml --port 0 -o -

# 等价的 TUI 启动方式
schemaui --schema ./schema.json --config ./defaults.yaml
schemaui tui --schema ./schema.json --config ./defaults.yaml
```

### 典型 TUI 流水线

```bash
schemaui \
  --schema ./schema.json \
  --config ./defaults.yaml \
  -o - ./config.toml ./config.json
```

```
┌────────┐  clap args   ┌──────────────┐ read stdin/files ┌─────────────┐
│  CLI   ├─────────────▶│ InputSource  ├─────────────────▶│ io::input   │
└────┬───┘              └──────┬───────┘                  └────┬────────┘
     │ diagnostics             │ schema/default Value          │
┌────▼─────────┐        ┌──────▼──────┐                        |
│Diagnostic    │◀───────┤ FormatHint  │                        │
│Collector     │        └──────┬──────┘                        │
└────┬─────────┘               │ pass if clean                 │
     │                         │                               │
┌────▼────────┐  build options └────────────┐                  │
│Output logic ├────────────────────────────▶│ OutputOptions    │
└────┬────────┘                             └────────────┬─────┘
     │ SchemaUI::new / with_*                        ┌───▼────────┐
     └──────────────────────────────────────────────▶│ SchemaUI   │
                                                     │ (library)  │
                                                     └────────────┘
```

### 共用 I/O 约定（TUI 与 Web 一致）

- **输入** – `--schema` / `--config` 接受文件路径、`file://` 或 `http(s)`
  URL（CLI 的 `remote-schema`）、内联文本，或 `-` 表示 stdin（schema 与 config
  不能同时走 stdin）。只给 config 时会通过 `schema_from_data_value`（或内嵌
  `$schema` / `#:schema` / YAML modeline）推断 schema。
- **诊断** – `DiagnosticCollector` 在 UI 启动前汇总格式问题、feature
  不匹配、stdin 冲突、已存在输出文件等。
- **输出** – 可以重复传
  `-o`，也可以一次列出多个目标。文件扩展名决定输出格式，`-`
  表示标准输出。省略所有目标时默认写标准输出；可用 `--temp-file <PATH>`
  指定备用文件。
- **通用标志** – `--no-pretty`（紧凑）、`--force` / `--yes`（覆盖）、`--title` /
  `--description`（传给 UI）。
- **Web 专属** – `--host` / `-l`（默认 `127.0.0.1`）、`--port` / `-p`（默认 `0`
  = 空闲端口）。
- **Shell 补全** – `schemaui completion <bash|zsh|fish|powershell>`（需
  `completion` feature）。

深入阅读：[`docs/zh/cli_usage.zh.md`](./docs/zh/cli_usage.zh.md) ·
英文：[`docs/en/cli_usage.md`](./docs/en/cli_usage.md)。

## 关键依赖项

| 库                                            | 用途                                      |
| --------------------------------------------- | ----------------------------------------- |
| `serde`, `serde_json`, `serde-saphyr`, `toml` | 解析和序列化模式/配置数据。               |
| `schemars`                                    | draft-07 模式表示，由 `schema` 模块使用。 |
| `jsonschema`                                  | 表单和覆盖层的运行时验证。                |
| `ratatui`                                     | 渲染小部件、布局、覆盖层和页脚。          |
| `crossterm`                                   | 输入路由器消耗的终端事件。                |
| `indexmap`                                    | 模式遍历的顺序保持映射。                  |
| `once_cell`                                   | 懒解析快捷键 JSON。                       |
| `clap`, `clap_complete`, `anyhow` (CLI)       | 参数解析、Shell 补全生成和友好的诊断。    |

## 文档映射

- `README.md` – 概述 + 架构快照（英文版本为事实来源）。
- `README.ZH.md` – 本中文概览文档（尽量与英文保持同步）。
- [a2ui-ask](https://github.com/YuniqueUnic/a2ui-ask) – AI agent 集成
  skill:prompt 模板、辅助脚本、示例与测试（见
  [AI Agent 集成](#ai-agent-集成)）。
- `docs/en/structure_design.md` – 英文版模式/布局/运行时设计，带有流程图。
- `docs/zh/structure_design.md` – 本中文架构指南，与英文版对应。
- `docs/en/cli_usage.md` – 英文 CLI 使用手册（输入、输出、管道、TUI/Web
  模式、示例）。
- `docs/zh/cli_usage.zh.md` – 中文 CLI 使用手册，与英文版对应。
- `docs/en/control-hints.md` – `x-control` / `x-slider-marks` / `x-visible-when`
  等展示提示，用于从 schema 决定字段使用哪种控件。
- `docs/en/web-ui-architecture-and-refactor-spec.md` – Web UI 架构说明。
- `docs/en/web-v1-theming-and-wasm.md` – Web Session API v1 约定、主题、
  可插拔前端，以及 WASM / Playground / Edge API 的整体设计。
- `docs/en/decisions/` – 支撑上述设计的各篇 ADR（契约版本化、主题、
  WASM/托管方案）。
- `docs/web.mix.png` – Web UI 截图（schema 表单 + 实时 JSON 预览）；
  `web.mix.dark.png` 为深色模式版本，README 会按系统主题自动切换。
- `docs/web.controls.*.png` – 各控件家族截图（滑块、范围、选项、外观），来自
  [`examples/controls-gallery.schema.json`](./examples/controls-gallery.schema.json)。

## 开发

- 在仓库根目录运行 `cargo fmt --all -- --check` 和
  `cargo test --workspace -F full --locked`。单独运行 Rust 集成测试、Web
  组件测试、feature 组合检查和打包测试的命令见[测试指南](./tests/README.md)。
- 将模块保持在约 600 行代码以下（硬上限
  800）。一旦行为增长，就拆分帮助程序，以保持 KISS 完整。
- 优先使用成熟的库（`serde_*`、`schemars`、`jsonschema`、`ratatui`、`crossterm`、`once_cell`），除非更改微不足道，否则不要编写定制代码。
- 每当管道、快捷键或 CLI 语义演变时，更新`docs/*`，以确保面向用户文档的真实性。

## 参考项目

1. https://github.com/rjsf-team/react-jsonschema-form
2. https://ui-schema.bemit.codes/examples

## 路线图

- [x] 在运行时解析 JSON Schema 并生成 TUI
- [x] 在运行时解析 JSON Schema 并生成 Web UI
- [x] 在编译时解析 JSON Schema，然后生成 TUI 代码，为运行时暴露必要的 API
- [x] 在编译时解析 JSON Schema，然后生成 Web UI 代码，为运行时暴露必要的 API
- [ ] 在运行时解析 JSON Schema 并生成交互式 CLI
- [ ] 在编译时解析 JSON Schema，然后生成交互式 CLI 代码，为运行时暴露必要的 API

## 社区链接

- [Linux.do](https://linux.do)

## 许可证

根据您的选择，本项目可在以下许可证下授权：

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) 或
  http://www.apache.org/licenses/LICENSE-2.0 )
- MIT license ([LICENSE-MIT](LICENSE-MIT) 或 http://opensource.org/licenses/MIT
  )

### 贡献

欢迎贡献！请随时提交拉取请求。

祝您编程愉快！

## Star 历史

<a href="https://www.star-history.com/#YuniqueUnic/schemaui&type=date&legend=top-left">
<picture>
  <source
    media="(prefers-color-scheme: dark)"
    srcset="
      https://api.star-history.com/svg?repos=YuniqueUnic/schemaui&type=date&legend=top-left&theme=dark
    "
  />
  <source
    media="(prefers-color-scheme: light)"
    srcset="
      https://api.star-history.com/svg?repos=YuniqueUnic/schemaui&type=date&legend=top-left
    "
  />
  <img
    alt="Star History Chart"
    src="https://api.star-history.com/svg?repos=YuniqueUnic/schemaui&type=date&legend=top-left"
  />
</picture>
</a>
