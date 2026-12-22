.PHONY: dev clean clean-preview
dev:
	@trap 'exit 0' INT; \
	trap 'docker compose down' EXIT; \
	docker compose up --build --menu=false

# Keep recent builds warm. Only sweep the project's Docker target volume.
clean clean-preview:
	docker compose run --rm --no-deps web cargo sweep --time 7 $(if $(filter clean-preview,$@),--dry-run) renderer
