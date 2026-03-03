.PHONY: up explain test test-llm verify-readonly

up:
	docker compose up --build

explain:
	cargo run -p aidoc-cli -- explain

test:
	cargo test --workspace

test-llm:
	cargo test --workspace --features llm

verify-readonly:
	./scripts/audit_no_write.sh
