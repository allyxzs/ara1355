.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1355 demo
serve: build
	./bin/ara1355 serve
grafico: build
	./bin/ara1355 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1355 grafico /tmp/ara1355-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1355-grafico-check.svg
	./bin/ara1355 demo > /dev/null
	./bin/ara1355 curate exemplo/pecas.json > /dev/null
clean:
	cargo clean
