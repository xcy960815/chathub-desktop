# 模型与 WebView 模块

修改模型切换、URL 持久化或 WebView 注入脚本时参考本文件，相关入口集中在 `src-tauri/src/models.rs`、`src-tauri/src/lib.rs`、`src-tauri/src/settings.rs`、`src/App.vue` 及 `src-tauri/src/*.js`。

## 1. 多模型支持与启动计划

- 当前聚合模型：`ChatGPT`、`DeepSeek`、`Grok`、`Gemini`、`Qwen`、`Doubao`（常量定义在 `src-tauri/src/settings.rs`）。
- 前端 `src/App.vue` 通过 `invoke('get_model_launch_plan')` 获取 `ModelLaunchPlan`（`url`、`openInSystemBrowser`、`title`、`notice`），决定是导航到目标模型还是显示“已在系统浏览器中打开”提示卡片。
- “再次打开”通过 `invoke('open_model_in_browser', { url })` 调用；`switch_model` 只负责将主窗口导航回外壳页面 `APP_SHELL_URL`（开发态 `http://localhost:1420/`，发布态 `tauri://localhost/`），避免重复弹出浏览器。

## 2. macOS Cloudflare / WebView 边界

- macOS 内置 WKWebView 无法可靠通过 Cloudflare Turnstile 人机验证，因此 macOS 上切换到 ChatGPT 时统一改为系统浏览器外开。
- `build_initialization_script()` 在 macOS 上**仅注入 `navigation_bridge.js`**，禁用 `stealth_bridge.js` 且不伪装 WebView UA（HTTP 请求使用的 `USER_AGENT` 单独管理）；非 macOS 平台仍同时注入 `stealth_bridge.js` 与 `navigation_bridge.js`。
- 调整上述策略前必须先按 [决策门槛](../core/decision-gates.md) 向用户确认，并参阅 [OAuth 问题总结](../../docs/oauth-issues.md)。

## 3. URL 持久化约束

- `is_app_owned_url()` 过滤 `tauri://`、`localhost`、`tauri.localhost`、`127.0.0.1` 等应用外壳/弹窗地址，严禁把自身页面误保存为模型最近访问 URL。
- `chatgpt.com/auth/...` 等瞬态错误/认证地址应回退到默认 URL，避免重启后卡在错误页。
