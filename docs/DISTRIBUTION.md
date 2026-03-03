# DISTRIBUTION

## Release Workflow

- 文件：`.github/workflows/release.yml`
- 触发：`v*` tag 或手动触发
- 流程：
  1. 先执行只读审计与测试（`--features llm`）
  2. 按平台构建二进制（`aidoc-cli --features llm`）
  3. 打包产物并生成 `.sha256`
  4. 上传到 GitHub Release

## LLM 运行前提

- 本地模型：`ollama`，默认端点 `http://localhost:11434`
- 远程模型：`openai`/`anthropic`/`custom`，需设置 `AIDOC_API_KEY`
- 仅发送脱敏后的 pack，支持 `--llm-dry-run` 预览请求体

## 产物命名

- `aidoc-v<version>-x86_64-unknown-linux-gnu.tar.gz`
- `aidoc-v<version>-x86_64-apple-darwin.tar.gz`
- `aidoc-v<version>-aarch64-apple-darwin.tar.gz`
- `aidoc-v<version>-x86_64-pc-windows-msvc.zip`

每个产物都会生成同名 `.sha256` 校验文件。

## Homebrew

- 文件：`homebrew-aidoc/Formula/aidoc.rb`
- 使用方式：
  1. 将 `version` 改为发布版本
  2. 将 `sha256` 占位符替换为真实值
  3. 提交到 tap 仓库发布

## npm

- 文件：`npm/package.json`, `npm/install.js`, `npm/bin/aidoc.js`
- 行为：
  1. `postinstall` 根据平台下载 Release 产物
  2. 解压后放到 `npm/bin/`
  3. `aidoc` 命令通过 `bin/aidoc.js` 转发到本地二进制

## 离线/内网回退

- 设置 `AIDOC_BINARY_PATH=/path/to/aidoc`
- `postinstall` 将直接复制本地二进制，不访问网络
