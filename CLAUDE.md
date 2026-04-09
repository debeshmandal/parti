# CLAUDE.md

## Project overview

Parti is a real-time 3D particle physics simulation. The Rust crate in `physics/` compiles to WebAssembly via wasm-pack; the output lands in `pkg/`. The Three.js frontend in `web/` imports from `pkg/` using the `parti-physics` alias defined in `web/vite.config.js`.

## Build commands

```bash
make wasm      # Rust → WASM (re-run after any change to physics/src/)
make install   # npm install for the web frontend (once)
make serve     # Vite dev server (http://localhost:5173)
make build     # production bundle into web/dist/
make dev       # wasm + serve in sequence
```

## Architecture

- `physics/src/simulation.rs` — main integrator; holds flat `Vec<f32>` position and velocity buffers
- `physics/src/spatial_hash.rs` — O(N) broad-phase grid; recomputed each step
- `physics/src/forces.rs` — spring/damping contact kernel
- `physics/src/lib.rs` — `SimulationHandle` wasm-bindgen wrapper; exposes raw memory pointers to JS
- `web/src/sim_bridge.js` — imports WASM module, wraps `SimulationHandle`, exposes `step()`, `getPositions()`, etc.
- `web/src/renderer.js` — Three.js instanced-mesh renderer + UnrealBloomPass composer
- `web/src/main.js` — app entry: boots WASM, creates GUI, runs animation loop

## Key constraints

- The Vite dev server must send `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` headers — these are already configured in `web/vite.config.js`.
- `pkg/` is committed to the repo so the frontend can be developed without a Rust toolchain. Rebuild it whenever `physics/src/` changes.
- Positions and velocities are read zero-copy from WASM linear memory using `Float32Array` views on raw pointers — avoid copying these buffers unnecessarily.

## Repo layout

```
physics/   Rust crate (wasm-pack target)
pkg/       wasm-pack output (committed)
web/       Vite + Three.js frontend
```
