# 验证规则

验证按改动风险选择最小充分集合；通过且无未解决风险时停止扩展，失败或出现新风险时继续针对性排查。

> 注意：本仓库 `package.json` 当前未配置 `test` 脚本，前端无自动化单元测试集；涉及 UI、托盘、WebView 或系统集成时须在交付中明确说明手工验证范围与未验证平台。

## 按改动风险分级验证

| 改动类型                                | 最小验证                                                                                                                                                   |
| --------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 文档（`AGENTS.md`、`.agents/`、README） | 本地相对链接存在、关键词与禁令检查、`pnpm exec prettier --check AGENTS.md .agents`、`git diff --check`                                                     |
| 前端 TS/Vue/CSS 局部改动                | `pnpm exec eslint <改动文件>`（或 `pnpm lint`）、`pnpm build`（含 `vue-tsc --noEmit`）                                                                     |
| 多入口弹窗（`proxy` / `shortcut`）      | 上项 + 检查 `vite.config.ts` 多入口输出及 `src-tauri/capabilities/default.json` 窗口名匹配                                                                 |
| Rust 后端改动                           | `pnpm fmt:rust`（或 `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check`）、`pnpm lint:rust`、`cargo check --manifest-path src-tauri/Cargo.toml` |
| OAuth / 钥匙串 / 代理 / 快捷键          | Rust 检查 + 明确标注真实钥匙串、OAuth 回调、代理或全局快捷键是否完成原生窗口手工验证                                                                       |
| 打包或配置改动                          | `pnpm build` + `pnpm tauri build`（如环境具备），并注明实际平台与启动检查结果                                                                              |

> 提示：`pnpm lint` 会执行 `eslint . --fix`，可能顺带修改未涉及文件；局部改动时可先只检查目标文件。

## 关键验证关注点

- **平台分支**：确认 macOS 与非 macOS 的 `#[cfg(target_os = "macos")]` 逻辑未被误混用（macOS 下 ChatGPT 外开浏览器且不注入 `stealth_bridge.js`）。
- **安全红线**：确认没有把 `src-tauri/.env` 凭据、OAuth Token 或异常 Cookie 写入日志、错误弹窗或文档。
- **应用外壳隔离**：确认 `is_app_owned_url` 正确过滤 `tauri://` 与本地开发地址，避免将外壳页面误存为模型会话 URL。

## 交付说明清单

最终回复至少包含：

- 改了什么。
- 为什么这么改。
- 做了哪些验证。
- 没有验证什么或还依赖哪些外部环境。
