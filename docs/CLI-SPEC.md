# CLI SPEC

## Commands

- `aidoc paste`
- `aidoc diagnose`
- `aidoc pack`
- `aidoc redact`
- `aidoc explain`

## Command Notes

- `paste` 在 M1 阶段不执行系统探针，仅处理 stdin 日志并生成 pack。
- `diagnose` 执行只读探针，支持 `--elevated` 权限校验。
- `diagnose` 会检测 Python/C/C++/构建工具（cmake/make/ninja）是否可用，并输出“可能原因 + 修复建议”。
- `pack` 需要两段 stdin（日志 + snapshot JSON），中间必须是 `---AIDOC-SECTION-BREAK---`。
- `pack` 会合并“日志规则命中 + 环境依赖命中”，并按置信度排序输出。
- `--llm on` 在当前构建返回退出码 `4`（M1 未启用 LLM provider）。
- 每次 `paste/diagnose/pack` 完成后会在 stderr 输出 JSON 日志，包含 `trace_id`。
- 当前规则库覆盖 40+ 高频错误签名，并包含对应验证命令与修复建议字段。

## Exit Codes

- `0`: 诊断完成且未命中问题
- `1`: 诊断完成且命中问题
- `2`: 工具错误
- `3`: 权限不足
- `4`: LLM 调用失败

## Scope

当前实现覆盖 M1-M2，并完成 M3 的首批高频规则扩展（40+ 规则）。
