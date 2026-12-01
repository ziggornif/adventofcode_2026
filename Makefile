.PHONY: day run test clippy

D ?=

define require_day
	@if [ -z "$(D)" ]; then echo "Usage: make $@ D=<n>"; exit 1; fi
endef

day: ## Crée le jour D à partir du template (make day D=3)
	$(require_day)
	@if [ -d d$(D) ]; then echo "d$(D) existe déjà"; exit 1; fi
	@cp -r template d$(D)
	@sed 's/__DAY__/d$(D)/' template/Cargo.toml.tpl > d$(D)/Cargo.toml
	@rm d$(D)/Cargo.toml.tpl
	@touch d$(D)/input.txt
	@echo "d$(D) créé — colle ton puzzle input dans d$(D)/input.txt"

run: ## Lance p1 et p2 du jour D en release
	$(require_day)
	@cargo run --release -q -p d$(D)

test: ## Tests du jour D (ou de tout le workspace si D est vide)
	@if [ -z "$(D)" ]; then cargo test -q --workspace; else cargo test -q -p d$(D); fi

clippy:
	@cargo clippy --workspace --all-targets -- -D warnings
