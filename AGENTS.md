# ChatHub Desktop AI 协作入口

本文件是后续 AI 进入本仓库时的薄入口与规则索引。长期有效的执行规则与架构边界放在 `.agents/`；`docs/oauth-issues.md` 记录 OAuth 与 WebView 问题排查现状，后续临时材料与归档分别放在 `docs/temporary/` 与 `docs/archive/`。

## 项目事实

- **定位**：基于 Tauri v2 构建的轻量级多模型 AI 桌面客户端（聚合并切换 ChatGPT、DeepSeek、Grok、Gemini、Qwen、Doubao），支持托盘常驻、全局快捷键、代理配置、开机自启与手动检查 GitHub Release 更新。
- **姊妹仓库（Electron 实现）**：本机路径 `/Users/opera/Documents/my-repositories/mac-desktop-chatgpt`。两者服务相同产品定位但技术栈独立；对照模型切换、会话恢复或托盘行为时可只读参考，不混用代码或构建配置。
- **技术栈**：
  - **桌面壳与后端**：Tauri 2（Rust 2021）+ `tauri-plugin-store` + `tauri-plugin-global-shortcut` + `tauri-plugin-positioner` + `tauri-plugin-autostart` + `tauri-plugin-opener` + `tauri-plugin-log` + `keyring` + `reqwest` + `tokio` + `dotenvy`
  - **前端**：Vue 3 + TypeScript（`~5.6.2`）+ Vite 6 + 原生 CSS 变量（多入口：`index.html`、`proxy.html`、`shortcut.html`）
  - **工具链**：pnpm + ESLint 9 + Prettier + Husky + commitlint + `vue-tsc` + Cargo / Clippy
- **已确定的平台与安全边界**：
  - macOS 上内置 WKWebView 无法可靠通过 Cloudflare 人机验证，ChatGPT 改为通过系统浏览器外开，主窗口回到应用外壳并展示提示卡片；macOS 上已禁用 `stealth_bridge.js` 指纹伪装脚本，仅保留 `navigation_bridge.js`。
  - Google OAuth 使用 PKCE + `state` 防 CSRF 与随机 localhost 端口回调；`access_token` / `refresh_token` 统一存于系统钥匙串（`keyring`），旧版明文数据启动时自动迁移，严禁回退为明文日志或配置。
  - `GOOGLE_OAUTH_CLIENT_ID` / `GOOGLE_OAUTH_CLIENT_SECRET` 通过编译期 `src-tauri/.env`（`src-tauri/build.rs` + `dotenvy`）注入，严禁提交真实凭据到仓库。
  - 本仓库当前未配置 JS 单元测试框架（`package.json` 无 `test` 脚本），也未启用 `.github/workflows/`。

## 先读什么

开始实现或排障前，按任务风险与影响范围按需建立上下文：

1. 先检查 `git status --short` 和目标文件差异。
2. 先读与任务直接相关的 `.agents/modules/` 与 `.agents/standards/` 文档。
3. 了解目录、多入口页面与前后端调用链时读 [项目总览](.agents/core/project-overview.md)。
4. 运行命令前读 [命令入口](.agents/core/commands.md) 并核对 `package.json`、`src-tauri/Cargo.toml`。
5. 涉及 IPC、权限、OAuth、模型启动策略或提交前读 [决策门槛](.agents/core/decision-gates.md) 与 [验证规则](.agents/core/verification.md)。
6. 排查 Google 登录或 WebView/Cloudflare 问题时补读 [OAuth 问题总结](docs/oauth-issues.md)。

## 规则索引

- [项目总览](.agents/core/project-overview.md)：真实目录地图、多入口窗口、IPC 命令与前后端调用链。
- [命令入口](.agents/core/commands.md)：开发、构建、lint、格式化与 Rust 检查命令。
- [决策门槛](.agents/core/decision-gates.md)：可直接推进 vs 必须先确认的边界、规则沉淀模板、精简优先与极简代码洁癖规则。
- [文档归属](.agents/core/documentation-policy.md)：`.agents/` 与 `docs/`（含 `docs/oauth-issues.md`）的归属规则。
- [验证规则](.agents/core/verification.md)：按改动风险分级的最小充分验证清单与交付要求。
- [Git 贡献与合并规则](.agents/standards/git-contribution-hygiene.md)：固定提交身份、禁止 AI 尾注、Merge commit、Husky 钩子与网络回退命令。
- [模型与 WebView 模块](.agents/modules/models-and-webview.md)：多模型启动计划、macOS 外开回退、JS 注入脚本与 URL 持久化边界。
- [OAuth、设置与系统集成模块](.agents/modules/oauth-and-settings.md)：OAuth PKCE/钥匙串、`.env` 编译期注入、托盘、代理/快捷键弹窗与更新检查。

## 默认工作方式

1. 定位功能域与最终用户可见行为。
2. 沿真实调用链定位：`src/App.vue` / `src/dialogs/*.ts` → Tauri `invoke` / `listen` → `src-tauri/src/lib.rs` 注册表 → `models.rs` / `commands.rs` / `oauth.rs` / `settings.rs` / `tray.rs` / `updater.rs`。
3. 核对上下游边界（多窗口权限、platform 条件编译 `#[cfg(target_os = "macos")]`、钥匙串与持久化）。
4. 写新代码前先用 `rg` 查重，复用已有实现。
5. 对照 [决策门槛](.agents/core/decision-gates.md) 判断是否需要先确认。
6. 保持现有分层：前端页面与弹窗负责 UI 交互，Rust 模块负责设置持久化、钥匙串、托盘、网络与窗口管理。
7. 做最小必要修改，不顺手重构无关模块。
8. 按 [验证规则](.agents/core/verification.md) 执行最小充分验证，并明确未验证项。
9. 未获用户明确授权不提交、不推送、不合并或改写历史，并遵守 [Git 贡献与合并规则](.agents/standards/git-contribution-hygiene.md)。

## 代码取舍

- **防过度防御**：几乎不会发生的边界或并发问题，先讲清概率并经用户确认后再加，严禁为“理论上更稳”私自膨胀代码。
- **入口单次校验**：外部数据（IPC 参数、代理地址、快捷键字符串、OAuth 回调参数、模型 URL、`tauri-plugin-store` 持久化数据等）只在边界校验一次，内部靠类型系统流转，禁止层层重复判断。
- **拒绝提前抽象**：单次使用的逻辑就近内联（至少 2 个长期真实调用方或隔离明确复杂性才抽公共模块），禁止无边界价值的换名/透传包装。
- **控制复杂度**：非必要不用 `try/catch`（禁止 `throw` + 紧邻 `catch` 当局部控制流），能单函数清晰搞定的别硬拆；语义不同路径保持分开，不硬合带开关的函数。
- **严格类型与减法优先**：TS/JS 禁写 `any`（外部/事件/错误边界收窄 `unknown` 后消费）；Rust 遵循强类型与 `clippy -D warnings` 零警告约束。改完默认追求相关代码变少，变多时必须是新的真实业务行为。

## 不要碰的内容

- `node_modules/`
- `dist/`
- `src-tauri/target/`（如存在本地构建产物）
- `src-tauri/.env`（含真实 OAuth 凭据，禁止写入仓库、日志或文档）
- 系统钥匙串中的真实用户 Token 与本地应用配置数据。

## 交付要求

每次交付至少说明：

- 改了什么。
- 为什么这么改。
- 做了哪些验证。
- 没有验证什么或还依赖哪些外部环境。
