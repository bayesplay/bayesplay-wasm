.PHONY: build clean build-wasm inline test

build: build-wasm inline

build-wasm:
	wasm-pack build --target web

inline:
	bunx wasm-inline --pkg pkg --out dist

test: build
	bun test

clean:
	cargo clean
	rm -rf dist pkg
