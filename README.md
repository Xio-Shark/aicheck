# aidoc

只读高权限轻量诊断工具（Rust）。

## 核心能力

1. `paste`：输入原始报错，输出结构化 handover pack。
2. `diagnose`：执行只读探针，输出环境快照，并检测 Python/C/C++/构建工具可用性。
3. `pack`：合并报错和快照，输出最终交接包。
4. `redact`：仅脱敏。
5. `explain`：解释将执行的探针范围与风险边界。
6. 自动输出“为什么在编译器/IDE 中不可用”的候选原因与修复建议。
7. 内置 80+ 条高频签名规则（pip/npm/git/docker/java/maven/gradle/cargo/go/代理/证书/权限/WSL）。

## 只读承诺

- 不写文件、不改配置、不改注册表、不改环境变量。
- 外部命令必须经过白名单执行器。
- 默认输出到 stdout。

## 本地运行

```bash
source ~/.cargo/env
cargo run -p aidoc-cli -- explain
printf "bash: pip: command not found\n" | cargo run -p aidoc-cli -- paste --format md
```

## LLM 摘要（可选）

```bash
source ~/.cargo/env
cargo run -p aidoc-cli --features llm -- \
  diagnose --format md --llm on --llm-provider ollama --llm-dry-run
```

- 配置优先级：CLI 参数 > 环境变量 > `~/.config/aidoc/llm.toml`（Windows 为 `%APPDATA%\\aidoc\\llm.toml`）
- 远程 provider（`openai`/`anthropic`）需设置 `AIDOC_API_KEY`

## 一键命令

```bash
source ~/.cargo/env
make explain
make test
make test-llm
make verify-readonly
```

## 合并协议（pack）

```bash
{
  printf "bash: pip: command not found\n"
  printf "\n---AIDOC-SECTION-BREAK---\n"
  printf '{"os":"linux","arch":"x86_64","shell":"bash","elevated":false,"path_preview":[],"toolchains":[],"proxy":{"http_proxy":null,"https_proxy":null,"no_proxy":null},"network":[]}\n'
} | cargo run -p aidoc-cli -- pack --format md
```

## Docker

```bash
cp .env.example .env
make up
```

## 分发（进行中）

- GitHub Release 工作流：`.github/workflows/release.yml`
- Homebrew Formula 模板：`homebrew-aidoc/Formula/aidoc.rb`
- npm 包装器：`npm/`（`postinstall` 下载对应平台二进制）

## 退出码

- `0`: 诊断完成且未发现问题
- `1`: 诊断完成且发现问题
- `2`: 工具自身错误
- `3`: 权限不足
- `4`: LLM 调用失败或当前构建未启用 LLM
