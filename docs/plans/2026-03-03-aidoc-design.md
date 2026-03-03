# aidoc Design (M1-M2)

## 范围

M1落地 `paste/redact/pack` 的完整链路，M2扩展 `diagnose` 自动探针。

## 架构

- `aidoc-core`: 模型与pipeline
- `aidoc-redact`: 脱敏
- `aidoc-signatures`: 规则命中
- `aidoc-output`: md/json 渲染
- `aidoc-sandbox`: 白名单只读执行器
- `aidoc-probes`: 系统与网络探针
- `aidoc-cli`: 命令入口
- `aidoc-llm`: 可选LLM接口

## 数据流

1. 读取输入
2. 归一化日志
3. 命中规则
4. 脱敏
5. 采集快照
6. 生成pack
7. 渲染输出

## 风险控制

1. 外部命令全量白名单
2. 默认短超时与输出截断
3. 无任何本地写入
