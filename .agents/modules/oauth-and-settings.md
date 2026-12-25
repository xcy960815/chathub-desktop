# OAuth、设置与系统集成模块

修改登录、设置读写、托盘、弹窗或更新检查时参考本文件。

## 1. Google OAuth 与凭据安全（`src-tauri/src/oauth.rs`、`src-tauri/build.rs`）

- 登录流程采用 PKCE + `state` 防 CSRF 与随机 localhost 端口回调，由托盘菜单触发 `start_login` / `logout`，通过事件 `login_success`、`login_error` 通知 `src/App.vue`。
- `access_token` / `refresh_token` 统一存储在系统钥匙串（`keyring`，支持 `apple-native`、`windows-native`、`sync-secret-service`）；启动时调用 `migrate_plaintext_tokens` 自动迁移旧版明文数据。
- 编译期由 `src-tauri/build.rs` 使用 `dotenvy` 读取 `src-tauri/.env` 中的 `GOOGLE_OAUTH_CLIENT_ID` 与 `GOOGLE_OAUTH_CLIENT_SECRET`（未配置时使用占位值，`CLIENT_SECRET` 留空走纯 PKCE）。
- **严禁**将 `src-tauri/.env` 或真实 Token 提交到仓库、写入日志或通过 `show_js_alert` 回显。
- `OAuthLogin` + `MergeSession` 方案因 Google 返回 403 已被移除，不要重新引入；历史背景见 [OAuth 问题总结](../../docs/oauth-issues.md)。

## 2. 设置与历史记录（`src-tauri/src/settings.rs`）

- 使用 `tauri-plugin-store` 持久化当前模型、各模型最近 URL、菜单语言（`"zh"` / `"en"`）、置顶状态（`always_on_top`）、代理地址/历史、全局快捷键/历史。
- 变更持久化字段时需考虑既有用户配置兼容性，并在修改前确认影响范围。

## 3. 独立设置弹窗（`dialog_windows.rs`、`commands.rs`、`src/dialogs/`）

- 代理设置弹窗（`proxy.html` + `src/dialogs/proxy.ts`）与快捷键设置弹窗（`shortcut.html` + `src/dialogs/shortcut.ts`）由 Rust 通过 `dialog_windows.rs` 独立打开。
- 弹窗窗口名 `proxy`、`shortcut` 必须同时在 `vite.config.ts` 的 `rollupOptions.input`、`src-tauri/capabilities/default.json` 的 `windows` 与 Rust 窗口管理中保持一致。

## 4. 托盘、快捷键、开机自启与更新（`tray.rs`、`lib.rs`、`updater.rs`）

- 托盘左键抬起（`MouseButtonState::Up`）触发主窗口显示/隐藏，避免按下+抬起重复切换；macOS `RunEvent::Reopen` 同样恢复显示并聚焦主窗口。
- 全局快捷键通过 `tauri-plugin-global-shortcut` 注册，默认 `Cmd/Ctrl + G`；开机自启通过 `tauri-plugin-autostart`（macOS LaunchAgent，带 `--hidden` 参数）。
- `updater.rs` 提供托盘手动检查 GitHub Release 更新的能力；涉及网络请求需复用带代理配置的 HTTP 客户端（`build_http_client`）。
