# 项目总览

## 真实目录结构

```text
.
├── index.html                        # 主窗口外壳入口（展示外开提示/加载态）
├── proxy.html                        # 代理设置弹窗独立入口
├── shortcut.html                     # 全局快捷键设置弹窗独立入口
├── vite.config.ts                    # Vite 多入口构建配置（main / proxy / shortcut）与 1420 开发端口
├── eslint.config.js                  # ESLint 9 flat config（Vue + TS + Prettier）
├── commitlint.config.js              # Conventional Commits 校验配置
├── docs/
│   └── oauth-issues.md               # Google OAuth 与 WebView / Cloudflare 问题现状与已尝试方案
├── src/
│   ├── main.ts                       # 主窗口 Vue 3 挂载入口
│   ├── App.vue                       # 外开提示卡片、模型启动计划调用与 login_success/login_error 事件监听
│   ├── style.css                     # 主界面基础样式与 CSS 变量
│   ├── vite-env.d.ts                 # Vite 类型声明
│   ├── assets/                       # 前端静态资源
│   └── dialogs/
│       ├── common.ts                 # 弹窗公共逻辑
│       ├── dialog.css                # 弹窗公共样式
│       ├── proxy.ts / proxy.css      # 代理设置弹窗逻辑与样式
│       └── shortcut.ts / shortcut.css# 快捷键设置弹窗逻辑与样式
└── src-tauri/
    ├── build.rs                      # 编译期读取 src-tauri/.env 注入 GOOGLE_OAUTH_CLIENT_ID/SECRET
    ├── Cargo.toml                    # Rust 依赖与 crate 配置（chathub_desktop / chathub_desktop_lib）
    ├── tauri.conf.json               # 应用标识、打包目标与 devUrl (http://localhost:1420)
    ├── capabilities/default.json     # main/proxy/shortcut 窗口权限声明
    └── src/
        ├── main.rs                   # 二进制入口
        ├── lib.rs                    # 插件注册、invoke_handler、托盘/快捷键初始化与 Reopen 恢复
        ├── models.rs                 # 模型启动计划（get_model_launch_plan / switch_model / open_model_in_browser）
        ├── commands.rs               # 代理与快捷键弹窗 IPC 命令
        ├── dialog_windows.rs         # proxy / shortcut 独立子窗口创建与管理
        ├── settings.rs               # 应用设置模型、模型 ID 与历史记录读写（tauri-plugin-store）
        ├── oauth.rs                  # Google OAuth PKCE 登录、回调监听、钥匙串存储与旧明文迁移
        ├── tray.rs                   # 系统托盘菜单构建与中英文刷新
        ├── updater.rs                # GitHub Release 手动更新检查
        ├── navigation_bridge.js      # 页面 URL 追踪脚本
        ├── stealth_bridge.js         # 非 macOS 平台的指纹伪装脚本（macOS 禁用）
        └── loading_overlay.js        # 加载遮罩注入脚本
```

## 核心 IPC 注册表（`src-tauri/src/lib.rs`）

- 模型启动：`models::get_model_launch_plan`、`models::open_model_in_browser`
- 代理弹窗：`commands::save_proxy`、`commands::close_proxy_window`、`commands::get_proxy_dialog_data`、`commands::remove_proxy_history`
- 快捷键弹窗：`commands::save_shortcut`、`commands::close_shortcut_window`、`commands::get_shortcut_dialog_data`、`commands::remove_shortcut_history`
- 事件通道（Rust → 前端）：`login_success`、`login_error`

## 窗口与多入口关系

`vite.config.ts` 将 `index.html`、`proxy.html`、`shortcut.html` 作为三个独立 rollup 入口打包；Rust 侧通过 `dialog_windows.rs` 打开对应弹窗窗口，并在 `src-tauri/capabilities/default.json` 中统一声明 `["main", "proxy", "shortcut"]` 的权限范围。
