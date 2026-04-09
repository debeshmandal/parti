# Build instructions

## Prerequisites

| Tool | Purpose | Install |
|------|---------|---------|
| Rust + Cargo | Compile the physics engine | https://rustup.rs |
| wasm-pack | Package Rust as WASM + JS bindings | `cargo install wasm-pack` |
| Node.js ≥ 18 | Run Vite dev server / build frontend | https://nodejs.org |

Verify everything is in place:

```bash
rustc --version
wasm-pack --version
node --version
```

## Install frontend dependencies (once)

```bash
cd web && npm install
```

Or via Make:

```bash
make install
```

## Building the WASM package

```bash
make wasm
```

This runs `wasm-pack build --target web` inside `physics/` and writes output to `pkg/`. Re-run whenever you change Rust source files.

## Development server

```bash
make serve
```

Starts the Vite dev server at <http://localhost:5173>. The server is configured with the `Cross-Origin-Opener-Policy` / `Cross-Origin-Embedder-Policy` headers required for `SharedArrayBuffer` (needed by some WASM features).

## Full build (WASM + frontend bundle)

```bash
make build
```

Produces a static site in `web/dist/`. Serve with any static file server, e.g.:

```bash
make preview   # uses vite preview on port 4173
```

## Common workflow

```bash
# First time
make install

# Iterating on Rust physics
make wasm && make serve

# Or everything at once (builds WASM then starts dev server)
make dev
```
