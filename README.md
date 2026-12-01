# Slope Orchard (斜坡果园)

The title opens onto a live orchard. Start or continue the campaign, follow the five stops on the stage map, browse the illustrated Almanac, or enter full-loadout Sandbox. **主页** returns to the title. A new visit to a stage begins in Prep.

Each campaign clear opens the next stop, from T1 through T5. The map keeps your best surviving hearts. **测试全解锁** opens practice runs for the current session. Practice victories leave campaign records intact. Grafting in Prep or Sandbox permanently reveals the resulting fruit in the Almanac. The audio button remembers your preference.

Desktop saves use `user://slope_orchard_save.json`. Web builds also store the same versioned record under `slope_orchard_save_v1` in browser localStorage. On startup the game uses the newest valid revision. Version 1 saves retain their collection, settings and records. An old T5 record becomes the best score at T4. Returning players earn the new T3 capture to unlock deployment and open the conveyor finale.

T1 through T4 start in **Prep**. Drag seeds onto hooks to choose species, move plants between hooks, or return a plant to the seed tray. T1 and T2 start with four plants and six usable hooks. Choose your master and press **开始守卫**. During battle, click fruit to drop it vertically or swipe across vines for angled cuts. The T2 reinforcement pauses combat until you plant one more seed on an empty hook.

T1 introduces the wild Hellhound. Feed it apples to recruit it. From T2 onward, 小黑 herds monsters, kicks parked pumpkins and heads spent melons back toward the vines. Swipe a ripe apple into its mouth to start a downhill dash, or wake it from a nap. Once recruited, 露露西 converts puddles into fragile oil. A purple diamond marks a monster whose next fruit hit deals double damage.

In T3, cut fruit through the cauldron mouth. Mature and giant fruit add 18% and 35%, or 25% and 45% for SlimeBerry. A Home Run adds ten percentage points. Green fruit makes smoke. Filling the pot recruits Lulucy and unlocks berry seeds and all ten two-plant recipes for either master.

T4 introduces JumpFrogs and FruitBees. Use a quake, bait, bubble or overhead fruit against frogs. Click or swipe a chime to knock nearby bees onto the slope before they spoil fruit and dive for the cottage.

T5 opens with a master choice. Start battle and drag arriving cards from the bottom belt onto hooks. A basic card can graft onto a compatible seed. Each conveyor planting yields one harvest. Six waiting cards pause delivery.

Prep and Sandbox share the same recipes. Drag a seed or a plant over another plant to preview the hybrid, then release to synthesize it. Either order gives the same fruit. Right-click a hybrid to split it or a single plant to clear it. Drag a plant to the seed tray to clear the whole hook. Hold Shift to swap hooks. In Sandbox, use right-drag for plant grafting and left-click to cut fruit.

| Parents | Fruit | Mature or giant harvest |
| --- | --- | --- |
| Berry + Pumpkin | 块魂滚怪球 | Carries slimes downhill. A heavy or a full ball scatters the passengers into a slime pool. |
| Apple + Pumpkin | 套娃皮纳塔瓜 | Bursts into a fan of apples on parking, breaking or Home Run. 小黑 can eat the apples. |
| Melon + Pumpkin | 打桩震地瓜 | Slams the ground, launches monsters and dents lids. A giant slam removes lids. |
| Berry + Melon | 吞怪大泡泡 | Swallows a monster, rebounds to chime height, then pops into a slime pool. |
| Apple + Melon | 三连弹珠串 | Splits on cutting into three fast marbles, or five when giant. |
| Apple + Berry | 糖渍诱饵果 | Sticks on landing and draws monsters in for five bites, or eight when giant. |
| Two apples | 双生红苹果 | Drops two apples per cut. |
| Two melons | 王冠甜瓜 | Rebounds higher and retains more energy. |
| Two pumpkins | 重甲巨南瓜 | Parks on the fifth heavy contact when giant. |
| Two berries | 巨泡粘液莓 | Spreads a slime pool twice as wide. |

Right-click near a falling ripe fruit or a parked pumpkin to launch a Flash-Step Home Run. The bar by the doorway fills over seven seconds. Swipe a giant apple left from the first hook to heal one heart, with a fifteen-second digestion cooldown. After defeat, **重新布阵** returns to Prep and **直接重试** restarts Battle with your chosen loadout. Conveyor retries restart the card schedule.

## Windows

Run from this directory with Rust 1.100.0 MSVC and Godot 4.7.2 installed.

```powershell
cargo test --workspace --locked --offline
cargo run --release --bin balance_sim
python scripts/check_font.py
powershell -ExecutionPolicy Bypass -File .\scripts\build.ps1
powershell -ExecutionPolicy Bypass -File .\scripts\run.ps1
```

The build script compiles and installs the release DLL, imports the Godot project, and runs a headless campaign and sandbox probe. Godot draws the scene and handles input and effects. The Rust core advances the orchard at 120 fixed simulation steps per second.

The build also renders five 480×270 showcase PNGs. To regenerate them independently, use the rendering command below. The runner uses a private in-memory journal and checks the live stage state before each capture.

```powershell
godot_console --path godot --resolution 960x540 --fixed-fps 30 --script res://scripts/showcase.gd
```

The images are written to `target/showcase_v06/`.

## Web

The Web preset uses the Godot 4.7.2 extensions-enabled, single-threaded template. Install the `rust-src` component and `wasm32-unknown-emscripten` target for the nightly toolchain, and put Emscripten 4.0.20 on PATH. The Web build uses immediate abort for compatibility with the template's WebAssembly exception ABI. [godot-rust WebAssembly compatibility discussion](https://github.com/godot-rust/gdext/issues/1119)

```powershell
$env:CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_RUSTFLAGS = '-Z unstable-options -C panic=immediate-abort'
cargo +nightly-2026-11-21-x86_64-pc-windows-msvc build -Z build-std=std,panic_abort --release --locked --offline --target wasm32-unknown-emscripten -p slope-orchard-extension --no-default-features --features web
Remove-Item Env:CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_RUSTFLAGS
Copy-Item target/wasm32-unknown-emscripten/release/slope_orchard_extension.wasm godot/native/
New-Item -ItemType Directory -Force dist/web
godot_console --headless --path godot --export-release Web ../dist/web/index.html
python -m http.server --directory dist/web 8000
```

Open `http://localhost:8000` in a WebGL 2 browser.
