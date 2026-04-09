// sim_bridge.js — WASM load + zero-copy Float32Array views into WASM linear memory.

let wasmExports = null;   // instance.exports — holds wasm.memory
let wasmNs      = null;   // ES module namespace — holds SimulationHandle class
let simHandle   = null;
let _posView    = null;
let _velView    = null;
let _n          = 0;

function _rebuildViews() {
  const buf    = wasmExports.memory.buffer;  // WASM linear memory ArrayBuffer
  const posPtr = simHandle.positions_ptr();
  const velPtr = simHandle.velocities_ptr();
  _posView = new Float32Array(buf, posPtr, _n * 3);
  _velView = new Float32Array(buf, velPtr, _n * 3);
}

export async function initWasm(n, boxSize) {
  wasmNs      = await import('parti-physics');
  wasmExports = await wasmNs.default();  // returns instance.exports (has .memory)
  _n          = n;
  simHandle   = new wasmNs.SimulationHandle(n, boxSize);
  _rebuildViews();
}

export function step(dt, mouseX, mouseY, mouseZ, mouseActive, mouseStrength) {
  simHandle.step(dt, mouseX, mouseY, mouseZ, mouseActive, mouseStrength);
}

export function getPositions() {
  // Guard against WASM memory growth (shouldn't happen, but just in case)
  if (_posView.buffer.byteLength === 0) _rebuildViews();
  return _posView;
}

export function getVelocities() {
  if (_velView.buffer.byteLength === 0) _rebuildViews();
  return _velView;
}

export function reinit(n, boxSize) {
  if (simHandle) simHandle.free();
  _n        = n;
  simHandle = new wasmNs.SimulationHandle(n, boxSize);
  _rebuildViews();
}

export function setSpringK(k)   { simHandle.set_spring_k(k); }
export function setDamping(d)   { simHandle.set_damping(d); }
export function rescaleVelocities(factor) { simHandle.rescale_velocities(factor); }
export function getBoxSize()    { return simHandle.box_size(); }
