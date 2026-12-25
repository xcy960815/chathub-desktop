# Git 贡献与合并规则

本文件约束 AI 与开发者在本仓库中的提交身份、commit message、分支合并方式、Hooks 与 GitHub 推送网络回退规则。

提交、推送、合并及其准备操作仅在用户明确授权时执行；授权提交不等于授权推送或改写历史。

## 固定提交身份

本项目提交身份统一使用：

```text
xcy960815 <18763006837@163.com>
```

执行已授权提交前核查：

```bash
git config user.name
git config user.email
git var GIT_AUTHOR_IDENT
git var GIT_COMMITTER_IDENT
```

若出现本机临时身份（如 `opera@macbookpro16.lan`、`Alikaaa`、`MacBook-Pro` 等），先在本仓库修正：

```bash
git config user.name xcy960815
git config user.email 18763006837@163.com
```

## 禁止 AI 协作者尾注

commit 只能归属于项目维护者本人，严禁在 commit message 中加入任何 AI 协作者、生成器或工具尾注：

```text
Co-Authored-By: ...
Generated with ...
noreply@anthropic.com
cursoragent@cursor.com
```

原因：GitHub 会识别 `Co-Authored-By` 并将 AI 账号计入仓库 contributors。

## 分支与 PR 合并

- 分支合入默认分支 `main` 统一使用 **Merge commit**，保留源分支原始提交与合并节点。
- GitHub PR 选择 **Create a merge commit / Merge pull request**（`gh pr merge --merge`），不使用 **Squash and merge** 或 **Rebase and merge**。
- 本地合并分支使用 `git merge --no-ff <分支名>`，即使可快进也保留合并节点。

## 本地 Hook

项目使用 Husky：

- `.husky/pre-commit`：执行 `npx lint-staged`（JS/TS/Vue 跑 `eslint --fix` + `prettier --write`；JSON/MD/HTML/CSS 跑 `prettier --write`）与 `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check`。
- `.husky/commit-msg`：执行 `npx --no -- commitlint --edit ${1}`，校验 Conventional Commits 规范。

不要删除或绕过现有钩子；提交时如找不到工具，显式补充 `PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.cargo/bin:$PATH"`。

## 推送前检查与网络回退

`origin` 当前为 HTTPS 地址 `https://github.com/xcy960815/chathub-desktop.git`（默认分支 `main`）。

推送前检查待推送提交是否包含 AI 尾注或异常身份：

```bash
git log origin/main..HEAD --format='%an <%ae>%n%cn <%ce>%n%B' \
  | rg -n 'Claude|claude|anthropic|Cursor|cursoragent|Co-Authored-By|Co-authored-by|Generated with'
```

检查无输出后再推送。普通 `git push` 出现 HTTP/2 framing layer 错误、连接超时或重置时，临时改用 HTTP/1.1 重试：

```bash
git -c http.version=HTTP/1.1 push origin HEAD
```

若后续切换为 SSH 通道且 22 端口被代理拦截，可临时改走 GitHub 官方 SSH over 443（不修改 `~/.ssh/config` 或 `origin`）：

```bash
GIT_SSH_COMMAND="ssh -o BatchMode=yes -o ConnectTimeout=10 -o StrictHostKeyChecking=accept-new -o HostName=ssh.github.com -o Port=443" git push origin HEAD
```
