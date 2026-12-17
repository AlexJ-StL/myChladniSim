.PHONY: dev
dev:
	@trap 'exit 0' INT; \
	trap 'docker compose down' EXIT; \
	docker compose up --menu=false
