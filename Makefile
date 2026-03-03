.PHONY: up explain test verify-readonly

up:
	docker compose up --build

explain:
	cargo run -p aidoc-cli -- explain

test:
	cargo test --workspace

verify-readonly:
	./scripts/audit_no_write.sh
