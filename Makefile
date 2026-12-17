.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1091 demo
serve: build
	./bin/ara1091 serve
grafico: build
	./bin/ara1091 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1091 grafico /tmp/ara1091-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1091-grafico-check.svg
	./bin/ara1091 demo > /dev/null
	./bin/ara1091 guide exemplo/casos.json > /dev/null
clean:
	cargo clean
