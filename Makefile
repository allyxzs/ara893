# ARA 893 — Arte Urbana
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara893 demo

serve: build
	./bin/ara893 serve

grafico: build
	./bin/ara893 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara893 demo > /dev/null
	./bin/ara893 plano exemplo/intervencao.json > /dev/null
	./bin/ara893 grafico /tmp/grafico-893.svg
	diff assets/grafico.svg /tmp/grafico-893.svg

clean:
	cargo clean
