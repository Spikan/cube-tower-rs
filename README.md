# Cube Tower

A fast, pure-Rust roguelite isometric tower defense game starring **The Cube** — built with a lightweight software renderer (`1280×720`) that compiles to both native desktop (`minifb` + `cpal`) and **WebAssembly** for GitHub Pages.

## Play Online
Once GitHub Pages deploys, play directly in the browser at:
`https://spikan.github.io/cube-tower-rs/`

## Features
- **Expanding Tile Paths & Forks:** Every wave lets you draft an upgrade card and expand or fork enemy lanes for higher gold rewards.
- **High-Ground Advantage:** Elevated tiles grant `+27.5%` damage and `+0.45` range per elevation tier.
- **4 Towers + Lv 3 Specializations:** Ballista, Mortar, Prism, and Shredder, each branching into 2 distinct Lv 3 paths.
- **4 Escalating Biomes:** Sunny Meadow, Frost Ridge, Amber Canyon, and Gothic Eclipse.
- **In-run XP & Persistent Meta-Upgrades:** Earn Cube Shards across runs to unlock permanent upgrades.

## Run Locally (Desktop)
```powershell
cargo run --release -p tower-app
```

## Build WebAssembly Locally
```powershell
.\build_web.bat
```
