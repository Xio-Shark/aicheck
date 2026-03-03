# aidoc Agent Rules

## Scope

- This project is a read-only diagnostic tool.
- Any state-changing action is forbidden by design.

## Hard Constraints

1. Do not write system files.
2. Do not modify registry, env vars, package managers, services.
3. Route all external commands via `aidoc-sandbox`.
4. Redact sensitive data before rendering output.
5. Emit handover pack only to stdout.

## Delivery Rules

- M1 focuses on `paste -> redact -> match -> pack`.
- Keep behavior deterministic and evidence-driven.
- Every candidate root cause must include verify commands.
