# 命令入口

所有前端命令以仓库根目录 `package.json` 的真实 `scripts` 为准；Rust 命令通过 `--manifest-path src-tauri/Cargo.toml` 执行。

## 开发与启动

```bash
pnpm install              # 安装依赖
pnpm dev                  # 启动 Vite 开发服务器（固定端口 1420）
pnpm tauri dev            # 启动 Tauri 桌面客户端开发模式
pnpm preview              # 预览 Vite 构建产物
```

## 检查与格式化

```bash
pnpm lint                 # eslint . --fix
pnpm format               # prettier --write .
pnpm lint:rust            # cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
pnpm fmt:rust             # cargo fmt --manifest-path src-tauri/Cargo.toml --all
```

只检查文档格式而不改动无关文件时，可执行：

```bash
pnpm exec prettier --check AGENTS.md .agents
```

## 构建

```bash
pnpm build                # vue-tsc --noEmit && vite build
pnpm tauri build          # 构建桌面端生产安装包
```

> 说明：本仓库 `package.json` 当前未配置 `test` 脚本；如需检查 Rust 编译或测试，可直接运行：
>
> ```bash
> cargo check --manifest-path src-tauri/Cargo.toml
> cargo test --manifest-path src-tauri/Cargo.toml
> ```
