# Slope Orchard (斜坡果园)

The title opens onto a live orchard. Start or continue the campaign, follow the ten stops on the stage map, browse the illustrated Almanac, or enter full-loadout Sandbox. **主页** returns to the title. A new visit to a stage begins in Prep.

Each campaign clear opens the next stop, from 1-1 through 1-10. The map keeps your best surviving hearts. **测试全解锁** opens practice runs for the current session. Practice victories leave campaign records intact. Grafting during a campaign battle or in Sandbox permanently reveals the resulting fruit in the Almanac. The audio button remembers your preference.

Desktop saves use `user://slope_orchard_save.json`. Web builds also store the same versioned record under `slope_orchard_save_v1` in browser localStorage. On startup the game uses the newest valid revision. Version 1 saves retain their collection, settings and records. Legacy T1–T4 map to 1-1, 1-2, 1-4 and 1-9. The v1 finale maps to 1-9 and the later hidden conveyor maps to 1-10.

1-1 opens with four apple vines. Other garden stages open with one apple in slot 0. Review the incoming enemies, choose a master and press **开始守卫**. Drag a free seed from the bottom bar onto an empty hook to plant it. Each card has its own cooldown. Drag **园艺剪** onto a vine to remove it. Garden drags slow the simulation to 0.35×. Start a gesture on the trellis to click-cut or swipe-cut fruit.

From 1-2 through 1-10, direct ripe fruit left into the cottage basket for 10–45 gold. A clear banks the full harvest and defeat banks half, rounded down. The title and stage map show the saved total. Practice runs keep their earnings separate from campaign savings.

1-1 introduces the wild Hellhound. Feed it apples to recruit it. From 1-2 onward, 小黑 herds monsters, kicks parked pumpkins and heads spent melons back toward the vines. Swipe a ripe apple into its mouth to start a downhill dash, or wake it from a nap. Once recruited, 露露西 converts puddles into fragile oil. A purple diamond marks a monster whose next fruit hit deals double damage.

In 1-4, cut fruit through the cauldron mouth. Mature and giant fruit add 10% and 20%, or 14% and 26% for SlimeBerry. A Home Run adds five percentage points. After a good feed the pot brews for 2.5 seconds and deflects incoming fruit. Green fruit makes smoke. Berry seeds are available in 1-4. Filling the pot recruits Lulucy and unlocks all ten two-plant recipes for either master.

1-7 introduces JumpFrogs and 1-8 introduces FruitBees. Use a quake, bait, bubble or overhead fruit against frogs. Drag the reserve chime onto an empty hook. Click or swipe it to knock bees onto the slope before their gnawing destroys a vine. Damaged vines recover after the bees leave.

1-5 deals bowling toys with Hellhound. The 1-10 harvest-night conveyor opens with a master choice and ends with the BoarKing. Both belts open with three cards. Start battle and drag arriving cards from the bottom belt onto hooks. A basic card can graft onto a compatible seed. Each conveyor planting yields one harvest. Six waiting cards pause delivery.

Unlocked garden battles charge one inspiration core per 100 points, up to two. Drag a ready seed over a base vine to preview the recipe and release to spend a core. Sandbox allows free grafts using a seed or another plant. Either order gives the same fruit. In Sandbox, right-click a hybrid to split it or a single plant to clear it. Drag a plant to the seed tray to clear the whole hook. Hold Shift while right-dragging to swap hooks. In Sandbox, use right-drag for plant grafting and left-click to cut fruit.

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

Right-click near a falling ripe fruit or a parked pumpkin to launch a Flash-Step Home Run. The bar by the doorway fills over seven seconds. Swipe a giant apple left from the first hook to heal one heart, with a fifteen-second digestion cooldown. After defeat, **战前整备** returns to Prep and **直接重试** restarts Battle with your chosen loadout. Conveyor retries restart the card schedule.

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

The build also renders five 480×270 showcase PNGs in target/showcase_v08. The runner uses an in-memory journal and advances the battle at a fixed step.

```powershell
godot_console --path godot --audio-driver Dummy --resolution 480x270 --fixed-fps 30 --script res://scripts/showcase.gd
```

The images are written to `target/showcase_v08/`.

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
