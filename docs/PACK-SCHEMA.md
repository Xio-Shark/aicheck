# PACK SCHEMA

```json
{
  "trace_id": "aidoc-1234-1710000000000",
  "issue_summary": "string",
  "repro_steps": ["string"],
  "key_error_evidence": ["string"],
  "environment_snapshot": {
    "os": "string",
    "arch": "string",
    "shell": "string|null",
    "elevated": true,
    "path_preview": ["string"],
    "toolchains": [{"name": "string", "version": "string"}],
    "proxy": {
      "http_proxy": "string|null",
      "https_proxy": "string|null",
      "no_proxy": "string|null"
    },
    "network": [{"target": "string", "status": "string"}]
  },
  "candidates": [
    {
      "id": "string",
      "category": "path|proxy|cert|permission|toolchain|dependency|version|wsl|network|unknown",
      "confidence": 0.87,
      "title": "string",
      "cause": "string",
      "evidence": ["string"],
      "verify_commands": ["string"],
      "fix_suggestions": ["string"]
    }
  ],
  "redactions": [{"kind": "string", "placeholder": "string", "count": 2}],
  "generated_at": "2026-03-03T00:00:00Z"
}
```

当启用 `--llm on` 且输出 `--format json` 时，CLI 会输出包装结构：

```json
{
  "pack": { "...同上..." },
  "llm": {
    "provider": "string",
    "model": "string",
    "endpoint": "string",
    "summary": "string|null",
    "payload_preview": "string"
  }
}
```
