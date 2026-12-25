# Commands run in the dev container. `make check RUN=` runs them on this computer.
export HOST_UID := $(shell id -u)
export HOST_GID := $(shell id -g)
export CODLING_COMMIT := $(shell git describe --always --dirty)

COMPOSE := docker compose -f dev/compose.yaml
RUN ?= $(COMPOSE) run --rm dev
REPOS ?= /cache/repos
REPO ?= .
OTLP_PORT ?= 4418
GRAFANA_PORT ?= 3400
# Without API keys, so agents can only use the subscription you are logged in with.
PLATFORM := env -u ANTHROPIC_API_KEY -u ANTHROPIC_AUTH_TOKEN CODLING_OTLP_ENDPOINT=http://127.0.0.1:$(OTLP_PORT)

.PHONY: help up down shell lint test check eval eval-rules eval-agent fix lab scores race trace telemetry-build release-build

help:
	@echo "make up           start Grafana at http://127.0.0.1:$(GRAFANA_PORT)"
	@echo "make down         stop it. Scores are kept"
	@echo "make shell        a shell with everything needed to work on Codling"
	@echo "make check        lint and test"
	@echo "make eval         score the ranking and the speed on real repos. Free"
	@echo "make eval-rules   score each rule of the library on labeled code. Free, takes seconds"
	@echo "make eval-agent   score work orders with real agents. Uses your subscription, needs TASKS and RESULTS"
	@echo "make fix REPO=..  codling fix on any repo, with a trace of every step. Uses your agent"
	@echo "make lab REPO=.. DO=\"steer --plan\"  any command on a fresh copy of a repo. See dev/evals/lab/run.sh"
	@echo "make scores       compare every version of Codling on all of the above"
	@echo "make race ON=..   races this version against one with a CHANGE or another STANDARD, on the code in ON"
	@echo "make trace        where the time of the last fix went. ID=... for another"
	@echo
	@echo "CODLING_EXPERIMENT=name tags a run, to compare it with others"

up:
	$(COMPOSE) up --detach --wait lgtm
	@echo "Grafana is at http://127.0.0.1:$(GRAFANA_PORT)"

down:
	$(COMPOSE) --profile dev down

shell:
	$(RUN) bash

lint:
	$(RUN) sh -c 'cargo fmt --all --check \
		&& cargo clippy --workspace --all-targets --locked -- -D warnings \
		&& cargo clippy -p codling --features telemetry --locked -- -D warnings'

# Codling checks itself: no more debt, and nothing against its own standards.
self:
	$(RUN) cargo run --quiet --locked -p codling -- check --strict $(if $(BASE),--base $(BASE))

test:
	$(RUN) cargo test --workspace --locked

check: lint test self

eval: up
	$(RUN) dev/evals/ranking/run.sh $(REPOS)

eval-rules:
	cargo build -q -p codling
	python3 -B dev/evals/rules/score.py --split dev
	python3 -B dev/evals/rules/score.py --split test

# Agents need your own login, so these run outside the container.
eval-agent: up release-build
	$(PLATFORM) python3 dev/evals/agent/run.py $(TASKS) $(RESULTS) --codling target/release/codling

fix: up
	$(PLATFORM) cargo run -q --release --locked -p codling --features telemetry --target-dir target/telemetry -- fix $(REPO)

telemetry-build:
	cargo build -q --release --locked -p codling --features telemetry --target-dir target/telemetry

lab: up telemetry-build
	$(PLATFORM) SETUP="$(SETUP)" TEST="$(TEST)" CHECK="$(CHECK)" dev/evals/lab/run.sh $(REPO) $(DO)

scores:
	@python3 dev/evals/scores.py

race:
	@python3 dev/evals/ladder/race.py . $(if $(CHANGE),--change "$(CHANGE)") \
		$(if $(STANDARD),--standard "$(STANDARD)") $(if $(INSTEAD_OF),--instead-of "$(INSTEAD_OF)") \
		--build "cargo build --release --quiet -p codling" --size target/release/codling \
		--test "cargo test --quiet --workspace" \
		$(foreach what,standard debt,--run "cd $(abspath $(ON)) && \$$OLDPWD/target/release/codling $(what) --json")

trace:
	@python3 dev/evals/scores.py trace $(ID)

# Exactly what gets released: only this package, so without telemetry.
release-build:
	cargo build --release --locked -p codling
