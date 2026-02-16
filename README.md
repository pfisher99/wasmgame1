# wasmgame1

A web-first 2D game engine bootstrap in Rust + WebAssembly, designed for static hosting on Cloudflare Pages.

## What this gives you

- A clean engine baseline with an explicit game loop and frame timing.
- Canvas2D renderer with world rendering helpers, text, and grid overlay.
- Input system with keyboard + mouse state snapshots (`pressed` and `just pressed`).
- Lightweight ECS-style world for entities, transforms, sprites, and velocity.
- Scene abstraction and a playable demo scene ready to replace with real game logic.
- Cloudflare Pages deployment-ready static site layout (`www/`).

## Project layout

- `src/lib.rs` WASM export entrypoint.
- `src/engine.rs` runtime bootstrap and `requestAnimationFrame` loop.
- `src/renderer.rs` draw pipeline and utility methods.
- `src/input.rs` browser event wiring and input snapshots.
- `src/world.rs` world/entity/sprite data model.
- `src/scene.rs` scene trait.
- `src/demo_scene.rs` example playable scene.
- `src/assets.rs` async text/byte fetch helpers.
- `www/` static web app shell.

## Local setup

1. Install target and tooling:

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
```

2. Build the wasm package into `www/pkg`:

```powershell
wasm-pack build --target web --release --out-dir www/pkg
```

3. Serve the static site (`www`) with any static server.

Example with Python:

```powershell
python -m http.server 8080 --directory www
```

Open `http://localhost:8080`.

## Cloudflare Pages

Use this in Cloudflare Pages build settings:

- Build command: `wasm-pack build --target web --release --out-dir www/pkg`
- Build output directory: `www`

You can also deploy manually:

```powershell
wrangler pages deploy www --project-name wasmgame1
```

## Next engine upgrades

1. Sprite atlas + texture batching (WebGL/WebGPU backend).
2. Fixed-step simulation with interpolation.
3. Scene stack and state serialization.
4. Audio mixer and streaming asset packs.
5. Network/replay scaffolding for deterministic gameplay systems.
