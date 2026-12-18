.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1499 demo
serve: build
	./bin/ara1499 serve
grafico: build
	./bin/ara1499 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1499 grafico /tmp/ara1499-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1499-grafico-check.svg
	./bin/ara1499 demo > /dev/null
	./bin/ara1499 catalog exemplo/busca.json > /dev/null
clean:
	cargo clean
