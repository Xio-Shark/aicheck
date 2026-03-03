# 项目规划（面向 Agents）：只读高权限的轻量诊断工具 `aidoc`

> **目标**：新手遇到 Windows/Linux/macOS 环境配置问题时，本工具在**可选高权限（管理员/root）**下执行**只读/测试型探针**，自动采集上下文、归因、生成**结构化诊断总结（handover pack）**。
> **硬约束**：**不得修改任何文件**（包括配置、注册表、环境变量、安装/卸载、写入日志文件）。只允许：读、执行只读命令、网络连通性探测、临时内存分析。
> **语言选择**：**Rust**（单文件静态/准静态分发、依赖可控、跨平台、性能好、二进制可小；无 VM/无运行时依赖）。

---

## 0) 总体原则（必须贯彻）

### 0.1 安全与权限

* 默认以普通权限运行；提供 `--elevated` 模式提示用户以管理员/root重启。
* **只读承诺**：工具内部禁止写文件与写注册表：

  * Rust 层面：不实现任何“写”路径；统一 IO 抽象中不暴露写接口。
  * 执行外部命令时：只允许白名单命令与参数组合，禁止 `setx`、`reg add`、`apt install`、`pip install` 等修改行为。
* 输出只打印到 stdout（用户自行复制或通过 shell 重定向 `aidoc diagnose > report.md`）。工具本身不写任何本地文件。

### 0.2 输出为“交接包”

* 工具不是“修复器”，是“诊断摘要器”：

  * 总结问题
  * 给出复现步骤
  * 给出环境快照
  * 给出根因候选树与验证命令
  * 全部**脱敏**后输出

### 0.3 可解释与可验证

* 每条判断必须附“证据”：日志片段 / 命令输出 / 规则命中。
* 给出下一步“验证探针”（仍是只读）。

---

## 1) 用户体验（CLI 交互设计）

### 1.1 核心命令

* `aidoc paste`

  * 输入：用户粘贴错误日志（stdin）
  * 输出：handover pack（Markdown/JSON）
* `aidoc diagnose`

  * 自动运行只读探针（系统/语言栈/网络/路径）
  * 可选：`--elevated`（提示并检测当前权限）
* `aidoc pack`

  * 输入：`paste` 的日志 + `diagnose` 的快照（通过 stdin 合并；不落盘）
  * stdin 分隔协议：使用 `---AIDOC-SECTION-BREAK---` 分隔日志部分与快照部分；第一段为错误日志，第二段为环境快照 JSON
  * 输出：最终 handover pack
* `aidoc redact`

  * 仅脱敏（用于用户先验检查）
* `aidoc explain`

  * 输出：本工具将运行哪些探针、每条探针的目的与风险（透明化）

### 1.2 通用参数

* `--format md|json`
* `--os auto|windows|linux|macos`
* `--lang auto|python|node|java|go|rust|docker|git`（自动识别+可强制）
* `--network on|off`（网络探针默认 `on`，但只做 HEAD/DNS）
* `--llm on|off`（默认 off；只做归纳，不做修复建议）
* `--llm-provider ollama|openai|anthropic|custom`（指定 LLM 供应商）
* `--llm-model <model-name>`（指定模型名称）
* `--llm-endpoint <url>`（覆盖默认端点地址）
* `--llm-dry-run`（显示即将发送的 payload，不实际请求）
* `--max-log-lines N`（默认 400）
* `--timeout ms`（默认 3000~8000）

---

## 2) 架构总览（可扩展、可插拔）

### 2.1 Pipeline（数据流）

1. **Input Ingest**：读取日志/命令输出（stdin 或运行命令）
2. **Normalization**：统一行尾、编码、去除颜色控制符
3. **Signature Match**：规则库命中（确定类别/候选根因）（在原始文本上匹配，避免脱敏破坏特征）
4. **Redaction**：脱敏（token/路径/邮箱/IP/私钥片段等）（匹配完成后再脱敏，结果中保留原始证据的脱敏版）
5. **Probe Planner**：根据命中类别决定要跑哪些探针（最小集合）
6. **Probe Runner**：只读执行器（白名单命令/内置 API）
7. **Evidence Builder**：生成证据片段、摘要要点、置信度
8. **Pack Generator**：输出 handover pack（md/json）
9. （可选）**LLM Summarizer**：把 pack 压缩成更短的“高级模型友好摘要”

### 2.2 关键模块

* `core/`：数据结构、pipeline、错误处理
* `collectors/`：Windows/Linux/macOS 探针
* `matchers/`：规则匹配器（regex/关键字/栈轨迹解析）
* `redactor/`：脱敏引擎（可配置规则）
* `sandbox/`：命令白名单、参数校验、超时与资源限制
* `output/`：md/json 渲染器
* `llm/`：可插拔 API 客户端（禁用时完全不引入依赖可选 feature）

---

## 3) “高权限但不改系统”的实现策略

### 3.1 权限检测

* Windows：检测是否管理员（Token elevation）
* Linux/macOS：检测 `geteuid()==0`

### 3.2 只读保证（工程手段）

* **命令白名单**：允许的命令 + 允许的参数模式（严格匹配）

  * Windows：`where`, `wmic`/`Get-CimInstance`（用 powershell 包装时要谨慎）, `reg query`（只 query）, `ipconfig`, `netsh winhttp show proxy`, `whoami /all`, `systeminfo`, `pip config list`, `npm config get`, `git config --list --show-origin`（注意脱敏）
  * Linux：`uname`, `lsb_release`, `env`, `printenv`, `which`, `ldd`, `ss`, `ip a`, `resolvectl status`, `curl -I`, `git config --list --show-origin`, `pip config list`, `npm config list`, `java -version`, `rustc -V`, `cargo -V`, `go version`
  * macOS：复用 Linux 白名单 + `sw_vers`, `system_profiler SPSoftwareDataType`, `scutil --proxy`, `xcode-select -p`, `codesign -dv`, `brew --version`, `brew config`
* **禁止写入**：任何可能改变状态的命令一律禁止（install/remove/set/export、注册表写、服务启停、删除文件、chmod 等）。
* **进程级资源限制**：

  * 每个探针子进程：超时 + 最大输出行数
  * Linux 可选：`setrlimit` 限制 CPU/内存（只读工具也要防卡死）
* **网络探针限制**：只做 DNS + HTTPS HEAD（不下载大文件、不发送敏感 payload）

---

## 4) 探针设计（Windows + Linux + macOS）

> 探针按“模块”定义，每个模块包含：目的、命令/API、输出抽取、风险等级（必须为只读/测试）。

### 4.1 系统与 Shell

* OS 版本、内核、架构、发行版（Linux）
* Windows 版本号、构建号、PowerShell 版本
* 是否 WSL/虚拟化环境检测（WSL env、/proc/version）

### 4.2 路径与可执行定位（新手最常见）

* `where python/pip/node/npm/java/javac/go/rustc/cargo/git/docker`
* PATH 分段摘要（只展示前 N 段，脱敏用户目录）

### 4.3 语言栈快照（只读）

* Python：`python -V`, `pip -V`, `pip config list`, `python -c "import sys;print(sys.executable);print(sys.path[:3])"`
* Node：`node -v`, `npm -v`, `npm config get registry`, `npm config list -l`（只抽取关键字段）
* Java：`java -version`, `javac -version`, `echo JAVA_HOME`
* Go：`go version`, `go env GOPATH GOROOT GOPROXY`
* Rust：`rustc -V`, `cargo -V`, `rustup show`（只读）

### 4.4 网络/代理/证书（你历史上高频踩坑）

* 代理环境变量：HTTP(S)_PROXY/NO_PROXY
* Windows：`netsh winhttp show proxy`
* Linux：读取环境变量；可选 `git config --global http.proxy`（脱敏）
* 连通性：`curl -I https://pypi.org` / `https://registry.npmjs.org` / `https://github.com`（超时短）
* 证书错误模式：识别 `CERTIFICATE_VERIFY_FAILED` / `x509` / `SSL: CERTIFICATE`

### 4.5 权限与文件系统（只读探针）

* 识别 `EACCES` / `Permission denied` / Windows ACL
* Windows：`whoami /all`（只抽取关键权限/组）
* Linux：`id`, `umask`, 对目标目录 `ls -ld`（只读）

### 4.6 依赖缺失/编译链（适配常见报错）

* Linux：`ldd` 检查关键二进制依赖（例如 openssl）
* Windows：检测 MSVC/Build Tools 存在性（只读：where + registry query）
* Rust 常见：linker/openssl/pkg-config 相关报错签名 → 建议验证命令（不自动装）

### 4.7 macOS 适配

* 复用大部分 Linux 探针（macOS 同为 Unix 系）
* 差异项：

  * 包管理器检测：`brew --version`（非 apt/yum）
  * 网络代理：`scutil --proxy`（替代 `netsh`）
  * 系统信息：`sw_vers`、`system_profiler SPSoftwareDataType`
  * Xcode CLI Tools 检测：`xcode-select -p`
  * 签名/公证状态：`codesign -dv`（只读验证）

---

## 5) 规则/签名引擎（核心能力）

### 5.1 规则模型（数据驱动）

每条规则包含：

* `id`：唯一
* `match`：regex/contains（多条）
* `category`：Path / Proxy / Cert / Permission / Toolchain / Dependency / Version / WSL
* `confidence_base`：基础置信度
* `evidence_extract`：提取哪些行作为证据（前后文 N 行）
* `probe_plan`：命中后应追加哪些探针模块
* `candidate_causes`：根因候选模板（可带变量填充）

> 规则文件建议内置为只读资源（编译进 binary），避免落盘更新与篡改。可选支持 `--rules-dir <path>` 加载外部规则文件（JSON/TOML），用于用户自定义规则扩展，不覆盖内置规则。

### 5.2 置信度计算

* 命中强特征（唯一报错码/固定短语）提高置信度
* 多规则同类命中（Proxy + Connection refused）合并增强
* 探针验证：例如命中 Proxy 后探针确认 HTTP_PROXY 指向不可达地址 → 置信度上调到 0.9+

---

## 6) 输出（handover pack 模板）

### 6.1 Markdown 输出结构（固定）

1. **Issue Summary**

   * 目标动作：安装/编译/运行
   * 当前失败点：一句话
2. **Repro Steps**
3. **Key Error Evidence**

   * 精选 20–60 行（脱敏）
4. **Environment Snapshot**

   * OS / Shell / 权限状态
   * Toolchain versions（表格）
   * PATH 摘要（截断）
   * Proxy/Cert 摘要（脱敏）
5. **Root Cause Candidates (Ranked)**

   * 候选 1（置信度）

     * 证据
     * 验证命令（只读）
   * 候选 2…
6. **Ask for Advanced Model**

   * “请给最短修复步骤 + 验证点；避免重装；兼容 Windows/Linux/macOS”
7. **Redaction Report**

   * 已脱敏类型清单（TOKEN/PATH/IP/EMAIL/KEY）

### 6.2 JSON 输出（用于接入更高级 agent）

* `issue`, `repro`, `evidence[]`, `snapshot{}`, `candidates[]`, `redactions[]`

---

## 7) LLM 接入（可插拔、本地/远程双模式、默认关闭）

### 7.1 Provider 抽象

定义统一 trait `LlmProvider`：

```rust
use async_trait::async_trait;

#[async_trait]
pub trait LlmProvider: Send + Sync {
    /// 发送脱敏后的 pack，返回压缩摘要（异步，因为所有 HTTP 调用都是异步的）
    async fn summarize(&self, pack: &RedactedPack) -> Result<String>;
    /// 返回 provider 名称（用于输出标注来源）
    fn name(&self) -> &str;
}
```

内置 Provider 实现：

| Provider | 类型 | 协议 | 说明 |
|----------|------|------|------|
| `OllamaProvider` | 本地 | Ollama REST API | 默认 `http://localhost:11434` |
| `OpenAICompatProvider` | 远程 | OpenAI Chat Completions API | 兼容 OpenAI/DeepSeek/Groq 等 |
| `AnthropicProvider` | 远程 | Anthropic Messages API | Claude 系列 |
| `CustomEndpoint` | 自定义 | 用户配置 URL + Header | 任意 OpenAI 兼容端点 |

### 7.2 配置方式

优先级：CLI 参数 > 环境变量 > 配置文件（只读）

* Linux/macOS：`~/.config/aidoc/llm.toml`（遵循 XDG）
* Windows：`%APPDATA%\aidoc\llm.toml`

```toml
# ~/.config/aidoc/llm.toml 示例
[provider]
type = "ollama"           # ollama | openai | anthropic | custom
model = "qwen2.5:7b"     # 模型名
endpoint = "http://localhost:11434"  # 可选，覆盖默认

# 远程 API（API Key 必须通过环境变量）
# type = "openai"
# model = "gpt-4o-mini"
# AIDOC_API_KEY 环境变量提供密钥
```

### 7.3 LLM 职责边界（硬约束）

* LLM 只做两件事：

  1. 把输出压缩成“更短的交接摘要”
  2. 把候选根因树的表达更清晰
* 禁止：让 LLM 生成“会修改系统的命令”作为默认建议（可以生成，但必须标注“⚠️ 潜在修改系统”，且放在“可选建议”区）

### 7.4 安全策略

* 送给 LLM 的内容必须是**脱敏后的** pack
* **本地模型**：无网络泄露风险，但仍然要脱敏（防止本地日志收集）
* **远程 API**：API Key 禁止硬编码，只允许环境变量 `AIDOC_API_KEY`
* 远程请求必须设置超时（默认 30s）
* `--llm-dry-run` 显示即将发送的 payload（用户可检查后再决定）

### 7.5 本地模型推荐

推荐小参数模型（适合诊断摘要场景）：

* Ollama: `qwen2.5:7b`、`llama3.1:8b`、`deepseek-r1:8b`
* 通过 Ollama 可直接对接 GGUF 量化模型，无需 GPU

### 7.6 LLM System Prompt 模板

发送给 LLM 的 system prompt 固定为：

```
你是一个环境诊断摘要助手。用户会提供一份脱敏后的诊断报告。
你的任务：
1. 用 3-5 句话总结核心问题
2. 从候选根因中挑出最可能的 1-2 个，解释原因
3. 给出最短修复路径（优先不重装）
禁止：编造不存在的证据、假设未提供的上下文。
修复命令如涉及系统修改，必须标注“⚠️ 潜在修改系统”。
```

---

## 8) 目录结构（Rust workspace，轻量可维护）

```
aidoc/
  Cargo.toml
  crates/
    aidoc-cli/          # CLI 入口，命令解析、stdout 输出
    aidoc-core/         # 数据结构、pipeline
    aidoc-sandbox/      # 命令白名单、参数校验、超时
    aidoc-probes/       # OS 探针（windows/linux/macos）
    aidoc-signatures/   # 规则与匹配器（内置规则资源）
    aidoc-redact/       # 脱敏引擎
    aidoc-output/       # md/json 渲染
    aidoc-llm/          # feature gate：llm
      providers/        # OllamaProvider, OpenAICompatProvider, AnthropicProvider
      config.rs         # llm.toml 解析
  resources/
    signatures/         # 规则源（构建时编译进 binary）
  docs/
    AGENTS.md           # 面向 agents 的执行规范（本文件可生成）
```

---

## 9) 面向 Agents 的执行规划（任务拆解 + 交付物）

### Agent-0：PM/系统架构 Agent（你当前要的）

**目标**：冻结需求、输出 ADR、输出接口与模块边界。
**交付物**：

* `docs/ADR-0001-readonly-elevated.md`
* `docs/CLI-SPEC.md`
* `docs/PACK-SCHEMA.md`

### Agent-1：Sandbox/安全 Agent（最高优先级）

**目标**：实现“只读保证”与白名单执行器。
**交付物**：

* `aidoc-sandbox` crate
* 命令白名单表（Windows/Linux 分开）
* 超时/输出截断/参数校验

### Agent-2：Redaction Agent

**目标**：实现脱敏引擎 + 脱敏报告。
**交付物**：

* `aidoc-redact` crate
* 规则：API Key、Bearer、Basic、SSH key block、邮箱、IP、用户目录、仓库凭据

### Agent-3：Probe Agent（Windows）

**目标**：Windows 探针模块化实现（只读）。
**交付物**：

* `probe_windows_system.rs`
* `probe_windows_path.rs`
* `probe_windows_proxy.rs`
* `probe_windows_toolchains.rs`

### Agent-4：Probe Agent（Linux + macOS）

**目标**：Linux 探针模块化实现（只读），同时包含 macOS 差异适配。
**交付物**：

* `probe_linux_system.rs`
* `probe_linux_path.rs`
* `probe_linux_proxy.rs`
* `probe_linux_toolchains.rs`
* `probe_macos_adapter.rs`（macOS 差异项：`sw_vers` / `scutil --proxy` / `xcode-select` 等）

### Agent-5：Signature/归因 Agent

**目标**：规则库 + 置信度合并。
**交付物**：

* 内置 80+ 高频规则（先覆盖 pip/npm/git/docker/java/cargo）
* 规则单元测试：给定日志片段必须命中预期类别

### Agent-6：Pack Generator Agent

**目标**：稳定输出 md/json，结构固定。
**交付物**：

* 模板渲染器（无外部模板引擎也可，纯 Rust）

### Agent-7（可选）：LLM Connector Agent

**目标**：实现多 Provider 的 LLM 接入层。
**交付物**：

* `LlmProvider` trait 定义与测试
* `OllamaProvider`：本地模型对接（Ollama REST API）
* `OpenAICompatProvider`：远程 OpenAI 兼容 API
* `AnthropicProvider`：Anthropic Messages API
* `llm.toml` 配置解析
* `--llm-dry-run` payload 预览模式
* `--features llm` 才编译，默认不启用

### Agent-8：Distribution Agent

**目标**：实现 Homebrew / npm / GitHub Release 分发流程。
**交付物**：

* GitHub Actions CI 矩阵构建配置（`.github/workflows/release.yml`）
* Homebrew Formula 模板（`homebrew-aidoc/Formula/aidoc.rb`）
* npm 包装器包（`npm/package.json`、`npm/install.js`）
* 跨平台二进制构建脚本

---

## 10) 开发规范（硬约束）

* **禁止写文件**：CI 加入“静态扫描 + 审计”，禁止出现 `std::fs::write/create` 等调用；如必须，编译期 feature 直接不包含。
* 外部命令执行：只能经 `aidoc-sandbox::run(cmdspec)`。
* 所有输出必须通过 `redactor` 处理后再渲染。
* 单元测试：每个规则、每个探针都要有“模拟输出”测试（避免在 CI 跑真实系统命令）。

### 10.1 退出码定义

| 退出码 | 含义 | 说明 |
|--------|------|------|
| `0` | 诊断完成，未发现问题 | 所有探针正常、无规则命中 |
| `1` | 诊断完成，发现问题 | 有规则命中、生成了 handover pack |
| `2` | 工具自身错误 | 参数错误、探针超时、白名单校验失败等 |
| `3` | 权限不足 | 需要 `--elevated` 但当前非管理员/root |
| `4` | LLM 调用失败 | 仅在 `--llm on` 时可能出现（连接失败/超时/API 错误） |

### 10.2 国际化

* 默认输出语言：英文（handover pack 面向 LLM 和社区提问，英文通用性最强）
* 可选 `--lang-output zh|en`（控制输出语言，不同于 `--lang` 控制语言栈探测）
* 中文支持范围：Issue Summary、Root Cause Candidates 的描述文本、验证命令说明
* 实现方式：规则的 `candidate_causes` 字段支持多语言模板（`causes.en` / `causes.zh`）
* 优先以最小实现落地，M1 阶段仅支持英文；M3 后考虑中文

---

## 11) MVP 里程碑

### M1：`paste → redact → match → pack`

* 不跑探针，仅靠用户粘贴日志生成 handover pack
* **依赖**：Agent-1（sandbox）+ Agent-2（redact）+ Agent-5（signatures）+ Agent-6（pack）
* **验收标准**：用 10 条真实报错日志输入，输出结构完整的 handover pack，规则命中率 ≥ 80%

### M2：`diagnose` 探针 + 规则驱动的探针计划

* 命中 Proxy/Path/Permission 等后自动追加探针
* **依赖**：M1 + Agent-3（Windows）+ Agent-4（Linux/macOS）
* **验收标准**：Windows/Linux/macOS 各跑通全量探针，无写操作、无超时崩溃

### M3：覆盖 80% 新手常见问题

* pip/npm/git/docker/java/rust/go 的常见报错签名与验证命令
* **验收标准**：内置 ≥ 80 条规则，规则单元测试 100% 覆盖

### M4：LLM 接入 + 分发

* LLM 摘要功能可用，三渠道发布流程跑通
* **依赖**：M3 + Agent-7（LLM）+ Agent-8（Distribution）
* **验收标准**：`brew install aidoc` 和 `npm install -g @aidoc/cli` 均可正常安装并运行

---

## 12) 你要的“最高权限”怎么落地（不破坏只读）

* 工具本身不提权（不做 UAC bypass），只做：

  * 检测当前权限
  * 提示用户用管理员/root 方式重启
* 在高权限下运行的价值：能读到更多系统信息（例如某些注册表读取、系统服务状态只读查看、受限目录属性查看），**仍然不做写操作**。

---

## 13) 分发与安装

### 13.1 分发策略

| 渠道 | 目标平台 | 产物 | 说明 |
|------|---------|------|------|
| GitHub Release | 全平台 | 静态链接二进制 | 主要发布渠道，CI 自动构建 |
| Homebrew | macOS / Linux | Formula | `brew install aidoc` |
| npm | 全平台 | 包装器包 | `npm install -g @aidoc/cli`，内含平台对应二进制 |

### 13.2 Homebrew 发布

* 维护 Homebrew Tap 仓库 `homebrew-aidoc`
* Formula 从 GitHub Release 下载预编译二进制（不从源码编译）
* CI 在 Release 时自动更新 Formula 的 SHA256 和版本号
* 安装命令：

  ```bash
  brew tap aidoc/aidoc
  brew install aidoc
  ```

### 13.3 npm 发布

* 采用"二进制包装器"模式（参考 esbuild/turbo 的做法）：

  * 主包 `@aidoc/cli`：JavaScript 入口，`postinstall` 脚本下载对应平台二进制
  * 可选：平台子包 `@aidoc/cli-darwin-arm64`、`@aidoc/cli-linux-x64`、`@aidoc/cli-win32-x64` 等
* 不依赖 Node.js 运行时执行核心逻辑；npm 只是分发渠道
* `npx aidoc diagnose` 即可使用
* **离线回退**：支持 `AIDOC_BINARY_PATH` 环境变量指向本地二进制，跳过 `postinstall` 下载；企业网络可配合内部镜像使用

### 13.4 CI/CD 流程

* GitHub Actions 矩阵构建：`{os: [ubuntu, macos, windows]} × {arch: [x64, arm64]}`
* Release Tag 触发：构建 → 测试 → 发布二进制 → 更新 Homebrew Formula → 发布 npm 包
* 版本号：SemVer，`CHANGELOG.md` 必须随版本更新

---
