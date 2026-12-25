# 文档归属规则

本项目将文档分为长期规则与研究/阶段性材料：

- `.agents/`：长期有效、反复指导 AI 和开发者实现、排障与验证的执行规则和稳定边界。
- `docs/`：当前存放专题问题分析与调研文档（如 `docs/oauth-issues.md`）；后续临时方案与历史记录分别放入 `docs/temporary/` 与 `docs/archive/`。

## 目录边界

- **根 `AGENTS.md`**：薄入口、技术栈事实、平台与安全红线及规则索引。
- **`.agents/core/`**：项目总览、命令入口、决策门槛、文档归属与验证规则。
- **`.agents/standards/`**：Git 贡献与合并规则等跨模块规范。
- **`.agents/modules/`**：模型与 WebView、OAuth/设置/系统集成等模块边界。
- **`docs/oauth-issues.md`**：Google OAuth 与 WebView / Cloudflare Turnstile 的现状汇总及已尝试方案，排查登录问题时按需阅读。
- **`docs/temporary/`**：尚未收口的临时方案或联调草稿；收口后把稳定结论吸收至 `.agents/`，原始记录移入 `docs/archive/`。
- **`docs/archive/`**：已吸收或已过期的历史记录，新任务默认不读。
- **`README.md`**：面向使用者的简介、快速开始与快捷键说明，不承担内部协作规范。

## 写文档时的默认动作

1. 长期规则与稳定边界直接写入 `.agents/`。
2. 专题排查结论先维护在 `docs/oauth-issues.md` 或 `docs/temporary/`，确认长期有效后提炼回 `.agents/modules/`。
3. 严禁把 `src-tauri/.env` 中的 `GOOGLE_OAUTH_CLIENT_ID` / `GOOGLE_OAUTH_CLIENT_SECRET`、用户 Token、Cookie 或真实会话 URL 写入任何文档。
