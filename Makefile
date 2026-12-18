.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1475 demo
serve: build
	./bin/ara1475 serve
grafico: build
	./bin/ara1475 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1475 grafico /tmp/ara1475-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1475-grafico-check.svg
	./bin/ara1475 demo > /dev/null
	./bin/ara1475 explore exemplo/clusters.json > /dev/null
clean:
	cargo clean
