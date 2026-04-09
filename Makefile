.PHONY: all wasm install build serve preview dev clean

export PATH := $(HOME)/.cargo/bin:$(PATH)

# ── WASM ──────────────────────────────────────────────────────────────────────
wasm:
	cd physics && wasm-pack build --target web --out-dir ../pkg

# ── Frontend ──────────────────────────────────────────────────────────────────
install:
	cd web && npm install

build: wasm
	cd web && npm run build

serve:
	cd web && npm run dev

preview:
	cd web && npm run preview

# ── Convenience ───────────────────────────────────────────────────────────────
# Build WASM then start the dev server.
dev: wasm serve

# ── Cleanup ───────────────────────────────────────────────────────────────────
clean:
	rm -rf pkg/* web/dist

all: build
