# ADR-0001: Read-Only Elevated Diagnostics

## 状态

Accepted

## 决策

`aidoc` 允许在管理员/root权限下运行探针，但严格禁止任何写操作。工具仅执行白名单只读命令、环境读取、网络HEAD测试和内存态分析。

## 约束

1. 所有外部命令必须经过 `aidoc-sandbox`。
2. 禁止 install/remove/write/setx/reg add/chmod/chown 等修改行为。
3. 输出仅到 stdout，不落盘。
4. LLM 输入必须先脱敏。

## 结果

1. 可以在高权限下获取更完整诊断上下文。
2. 不承担修复动作，只提供可验证证据与候选根因。
