# ARA 528 — Culinária
.PHONY: build test demo compras serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara528 demo

compras: build
	./bin/ara528 compras

serve: build
	./bin/ara528 serve

grafico: build
	./bin/ara528 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara528 grafico /tmp/grafico-528.svg
	diff assets/grafico.svg /tmp/grafico-528.svg

clean:
	cargo clean
