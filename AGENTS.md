# AGENTS.md

Guidance for coding agents working on **CyberpunkVR Port**: a full 6DoF VR mod for Cyberpunk 2077 **2.5** (PC).
It ships as one native DLL (`cyberpunkvrport.dll`) started by its own loader, plus an archive, TweakDB records,
shaders and config. Upstream: <https://github.com/dariulone/cyberpunk-vr-port>. `README.md` is the player-facing
description of features and controls; read it before changing behaviour players can see.

## Repository map

| Path | What it holds |
|---|---|
| `rust/` | The Cargo workspace (`rust/Cargo.toml`, toolchain pinned to 1.93.0 in `rust-toolchain.toml`). Most new code goes here. |
| `rust/crates/cvr-*` | The port's crates: `cvr-loader` (the `bin\x64\XINPUT9_1_0.dll` loader), `cvr-engine` / `red4ext-abi` (the REDengine boundary), `cvr-rig` (VRIK), `cvr-body`, `cvr-camera`, `cvr-input`, `cvr-xr` (OpenXR), `cvr-render`, `cvr-gpu` (D3D12), `cvr-settings` (`vrport.ini`), `cvr-physhands`, `cvr-host`, `cvr-ffi` (the `cvr_rust.lib` staticlib the C++ half links), `cvr-tool`. Each crate's `lib.rs` header says what it owns. |
| `rust/crates/xtask` | Build, packaging and release (`cargo xtask ...`). |
| `rust/shaders` | The port's own shaders, written in Rust (rust-gpu), on a separate nightly pinned in `rust/shaders/rust-toolchain.toml`. The compiled DXIL is committed in `rust/crates/cvr-gpu/shaders`. |
| `rust/exported-data.txt`, `rust/exported-functions.txt` | Symbols the DLL exports by name for the tools (`CyberpunkVR_*`). Add a line when Rust defines a new `#[no_mangle]` export. |
| `src/`, `include/` | The C++ half (render hooks, stereo, frame generation, overlay, Lua host...). It still links into the same DLL while the migration to Rust goes on. |
| `CMakeLists.txt`, `cmake/` | The C++ build, which also runs cargo for the Rust half (`cmake/RustStaticlib.cmake`). `cmake/RustBuildEmptySources.txt` lists C++ files whose code has moved to Rust; `cmake/MainPendingRust.txt` lists C++ files still waiting for their Rust port. |
| `mods/` | Game-side data shipped in the package: `archive/` (WolvenKit archives and `.xl` manifests), `tweaks/` (TweakDB YAML), `config/` (`UserSettings.json` game-settings preset, input XML, `CyberpunkVR_*.ini` grip poses), `redscript/`, `cet/` (Lua mods, also used as the source of some logic tested by `tools/`), `resources/`. |
| `externals/` | Third-party code and git submodules (RED4ext.SDK, MinHook, FidelityFX, Streamline, ...). `externals/patches/` holds the patches `cargo xtask sdk` applies to the pinned RED4ext SDK. Do not edit vendored code in place. |
| `tools/` | Test harnesses and research tools, one folder per area (`weapon_tests`, `vrik_tests`, `single_pass_tests`, `quickboot_tests`, `sim_harness`, `patchday`, ...). |
| `docs/` | Engineering notes: reverse-engineering findings (`cp2077-*`), dated investigations, runbooks and plans. Some are in Russian. |
| `scripts/` | PowerShell deploy and packaging helpers. |
| `notes/` | Asset and pipeline notes (tactical belt, takeover camera...). |

## Building

The toolchain is Windows-only: Visual Studio Build Tools (MSVC, x64), CMake ≥ 3.24, and Rust via rustup (the
pinned toolchain installs itself from `rust/rust-toolchain.toml`). Run Cargo commands from `rust/`.

- `cargo xtask build [--build-dir DIR] [--config Release]`: configures and builds the full plugin (CMake + cargo).
  The first configure fetches OpenXR, ImGui, pugixml, yaml-cpp and redscript, so it needs network access.
- `cargo xtask dist [--version X.Y.Z] [--zip]`: lays out the tester package under `dist\CyberpunkVRPort-<version>`.
- `cargo xtask release --version X.Y.Z`: build + dist + symbols zip. Releases are the maintainer's job.
- `cargo xtask shaders --check`: rebuilds the shaders and compares them with the committed DXIL. Run it after touching
  `rust/shaders`, and commit the regenerated files under `rust/crates/cvr-gpu/shaders`.
- `cargo xtask sdk DIR`: makes or checks the pinned RED4ext SDK.

If the machine lacks MSVC, CMake or Rust, say so instead of guessing that a change compiles. Do not install
toolchains or start long builds without asking.

## Testing

- **Rust unit tests:** from `rust/`, `cargo test -p <crate>` for the crate you changed (the workspace has a few
  hundred `#[test]`s; pure logic in `cvr-rig`, `cvr-body`, `cvr-input`, `cvr-render` and `cvr-settings` is tested
  without the game). `cargo clippy -p <crate>` must stay clean.
- **Python / Lua tests:** the scripts in `tools/*_tests` run directly, e.g. `py -3.13 -B tools/weapon_tests/test_grip_arc.py`.
  Several load the Lua sources from `mods/cet` through `lupa`. Run the ones next to the code you changed.
- **C++ test executables:** some `tools/*_tests` folders have their own `CMakeLists.txt` with `ctest` targets.
- **In-game validation** is expensive (build, deploy, launch, load a save). Do the static work first: find the exact
  engine function or hook point and check it before you propose a build. Live probes come last.
  When live validation is needed, follow the *VR live validation* section below.

## Deploying to a game install

- The installed layout is `<game>\cyberpunkvrport\` (DLL, settings in `config\vrport.ini`, log in
  `log\cyberpunkvrport.log`), started by `<game>\bin\x64\XINPUT9_1_0.dll` since 0.2.6 (`powrprof.dll` up to 0.2.5.9;
  the deploy script moves the old loader aside once).
- `scripts/deploy_plugin.ps1 -GameRoot <game>` replaces only the DLL and the loader, keeps the previous DLL and the
  last log, and refuses to run while `Cyberpunk2077.exe` is open. Close the game first. Never deploy to a
  game install you were not pointed at.

## Hand smoothing (where hand or aim lag comes from)

When a player reports that the hands or a held weapon "trail" or feel smoothed, check these layers in order. They
were traced in the code on 2026-11-29 (game 2.5, mod 0.2.6).

1. **The hand filter** (`rust/crates/cvr-xr/src/publish.rs`, `Filters::smooth`): the only lag on both controllers
   in normal play. It runs on the poses published to the VRIK solve, in UEVR's form: each frame the position moves
   `rate * dt * max(1, |error|)` of the way to the controller and the rotation `rate * dt * |dot|` (an exponential
   time response on the native frame path). The time constant is about `1 / rate` seconds. It runs in world space
   unless `CyberpunkVR_HandFilterInWorld` is 0, and skips a hand on the steering wheel.
   - The rate depends on the equipped weapon class (`CyberpunkVR_WeaponClass`). Defaults are in
     `rust/crates/cvr-render/src/used_moved_exports*.rs`: `xr_hand_lerp_speed` 25 (no weapon, and the fallback),
     `xr_hand_lerp_pistol` 25, `xr_hand_lerp_rifle` 25 (~40 ms), `xr_hand_lerp_shotgun` 20 (~50 ms),
     `xr_hand_lerp_sniper` **10 (~100 ms, clearly visible)**, `xr_hand_lerp_melee` 35. A class rate of 0 falls back to
     `xr_hand_lerp_speed`; `xr_hand_lerp_speed` 0 turns the filter off. Values are clamped to 0..100.
   - Under frame generation the rate is multiplied by `xr_hand_lerp_framegen_scale` (1.10; 0 bypasses the filter).
   - The per-class keys are only in `vrport.ini` (parsed in `cvr-settings` `live_controls.rs` and the C++
     `src/Core/LiveControlsParse.cpp`). On this fork, `feature/hand-smoothing-slider` adds one overlay slider over
     all of them, `xr_hand_smoothing` (`cvr_settings::hand_smoothing`, Controls tab, 0-200 %, default 100): each
     class's rate is divided by the percent, so 0 turns the filter off.
2. **The two-handed steer** (`rust/crates/cvr-rig/src/vrik/two_hand.rs`, `update_support`). The classic steer
   (`xr_two_hand_aim` 1/2) has its own low-pass, `CyberpunkVR_TwoHandAimTau`, scaled by the leverage; upstream 0.2.6
   set it to **0 (off)**, because the controllers already come through the hand filter. The fork's direct mode
   (`xr_two_hand_direct`, rifles/shotguns/precision rifles) has no low-pass at all. Both share the `AIM_X` spring
   (`CyberpunkVR_TwoHandEngageMs` / `CyberpunkVR_TwoHandAimReleaseMs`), which only eases the steer in at the grab and out at the release.
   Any lag felt *during* a two-handed hold therefore comes from layer 1 on both hands, which the steer direction
   inherits.
3. **Physical hands** (`xr_hand_physics`, `rust/crates/cvr-rig/src/vrik/physhands/adjust.rs`): with a weapon
   equipped, the drawn hand follows tracking frame for frame while it touches nothing; only contact with the world
   (a barrel on a wall) bends it, eased over about 30-40 ms. Not a source of lag in free air.

Do not add another low-pass on top of these to fix jitter, and do not lower a rate to hide a tracking glitch: name the
layer first.

## Code conventions

- **Rust first.** New logic goes into the matching `cvr-*` crate. Touch the C++ half only for code that has not been
  ported yet, and keep both halves in agreement where they share state (exported variables, settings names).
- **Do not run `cargo fmt` on the workspace.** There is no `rustfmt.toml` and the code is written to about 120
  columns, so a workspace format would rewrite thousands of lines. Match the surrounding style by hand, or format only
  the lines you wrote.
- `unsafe_op_in_unsafe_fn` is denied: every unsafe operation sits in its own `unsafe {}` block with a comment that
  says why it is sound.
- A panic must never cross into the game: entry points the engine calls go through `cvr_host::guard::guard`
  (`rust/crates/cvr-host/src/guard.rs`); calls into game code use `cvr-engine`'s `guarded_call*` helpers. Release
  builds keep full debug info so tester dumps resolve; leave the profiles in `rust/Cargo.toml` alone.
- Comments explain *why* in plain sentences and name the files, settings or engine functions they depend on. Follow
  the existing tone and line width (about 120 columns, in Rust, C++ and CMake alike).
- **Settings:** a new option lives in `cvr-settings` (parsed from `vrport.ini`; its default is set in the settings
  struct in code, e.g. `live_controls_block.rs`, since `vrport.ini` is written on the player's machine), keeps the
  C++ mirror in `include/Core/LiveControls.hpp` in step while it exists, and is reachable from the VR menu / F10
  overlay. A new gameplay option is **off by default** unless the maintainer decides otherwise.
- **Line endings matter.** `.gitattributes` forces LF on the package's text data (`mods/config`, `mods/tweaks`, `.xl`
  manifests, the shader manifest) and marks `*.archive`, `*.ent`, `*.dtex`, `*.dxil` binary. Never re-save those with
  CRLF or let a tool rewrite a binary.
- Engine addresses and layouts change between game patches. Do not hard-code a new address without the pattern or
  check the rest of the code uses; `docs/patchday-runbook.md` describes how addresses are moved to a new game build.
- **Overlay text is a printf format.** In `rust/crates/cvr-render/src/ui.rs`, `ui::tooltip(text)` goes through
  `set_tooltip(fmt, &[])` to the C runtime's formatter, and so do `ui::text`, `text_disabled`, `text_wrapped`,
  `text_colored` and `set_tooltip` (ImGui slider formats such as `c"%.0f %%"` follow the same rule). Every literal percent sign must be written `%%`, and text that is not yours (a
  path, a weapon or item name) goes in as a `%s` argument or through `ui::text_unformatted`. A lone `%` is not
  harmless: on 2026-11-29 a tooltip reading "100 % - (default)" and "0 % turns the smoothing off" crashed the game
  twice (EXCEPTION_ACCESS_VIOLATION reading 0x8 in `ucrtbase.dll`), because `% t` is a conversion that reads an
  argument nobody passed. It crashed without the tooltip being hovered: the VR menu records every tooltip of the
  page it mirrors. After adding UI text, grep it for a lone percent sign, e.g. `(^|[^%])%( |$|[^%sdfuixXcp.0-9lh+#*-])`.

## Reverse engineering

- Prefer static analysis (byte decode, xrefs, vtable walks) to runtime probing.
- With ida-pro-mcp on the Cyberpunk 2077 database, **never call `decompile_function` or `disassemble_function`**:
  they crash IDA. Read raw bytes and decode them, and navigate with `get_xrefs_to`, `get_callers` and data reads.
  MCP calls can time out after about 1 s; check the connection before you assume a crash.
- Write a finding down in `docs/` (dated file name, what was proven and how) when it will matter again.

## Reading a game crash

- The game writes each crash to `%LOCALAPPDATA%\REDEngine\ReportQueue\Cyberpunk2077-<date>-...\`: `stacktrace.txt`
  (the exception and the address read), `report.txt`, and `Cyberpunk2077.dmp`. The port's own log is
  `<game>\cyberpunkvrport\log\cyberpunkvrport.log` (the run before it is `cyberpunkvrport.prev.log`).
- The fault is often in a system DLL (`ucrtbase.dll`, `ntdll.dll`) with no usable stack. Then read the dump's
  exception record, the registers and the faulting thread's stack, map every value that falls inside
  `cyberpunkvrport.dll` to an RVA, and resolve those RVAs with dbghelp (`SymFromAddr`, `SymGetLineFromAddr64`)
  against the `cyberpunkvrport.pdb` next to the deployed DLL in the build tree (check that the DLL hashes match). A
  register that points into `.rdata` names the string being formatted; that is how the tooltip crash above was found.
- Two identical reports in a row after a deploy point at the newest change: check it first.

## Git and pull requests

- Release commits on `main` read `X.Y.Z.W: short list of player-visible changes`. The version lives in
  `CMakeLists.txt` (`project(... VERSION ...)`) and `rust/Cargo.toml`; leave version bumps to releases.
- One feature or fix per pull request, with no unrelated reformatting, CI files or local tooling in it. Describe
  what a player sees, which settings were added (and their defaults), and how it was tested (unit tests, harness,
  live).
- **Fork integration branch:** on this fork, `all-features` gathers every feature at once so a new addition never
  replaces the previous one in the build being played. Each feature is still written on its own `feature/<name>`
  branch from `main`, then merged into `all-features` (never reset or force-pushed); build and deploy from
  `all-features`. Upstream PRs never come from `all-features`: they cherry-pick the feature's commits onto a clean
  branch from `upstream/main`.
- **Fork feature list:** every feature or fix added on a `feature/<name>` branch gets its entry in `FORK_FEATURES.md`
  (fork only, on `main`): a row in the overview table (option, menu location, default, live-test state) and a section
  saying what the player sees and which code it touches. Update the entry when the feature changes, is merged into
  `all-features-latest`, is confirmed live or goes upstream.
- **Upstream overlap check:** whenever upstream changes are pulled in (`git fetch upstream`, a merge of `upstream/main`
  into `main` or `all-features-latest`), compare them with every entry of `FORK_FEATURES.md` before building, and
  tell the user when upstream now does the same thing as one of the fork's features or fixes, or something close to
  it: same behaviour, same setting name, same code path (for example a new hand-smoothing control, a two-handed aim
  mode, a sprint or jump/dash change). Name the fork branch, the upstream commit and what overlaps, and ask whether
  to keep, adapt or drop the fork's version; do not drop or rewrite a fork feature on your own. Also report when
  upstream touched the same code as a fork feature without a conflict, since the merge may have changed its behaviour.
- Do not commit build outputs (`build/`, `dist/`, `rust/target/`), game files, saves, captures or logs that contain
  personal paths.

# VR live validation

- A normal `launch_game` call only opens the launcher or executable. It is not the save autostart path.
- For an owned autostart, stop any existing `Cyberpunk2077.exe`, make the OpenXR Simulator active with `register-runtime.ps1` using the absolute `openxr_simulator.dll`, then run `py -3.13 -B tools/quickboot_tests/launch_to_save.py --timeout 300 --save <save> --simulator <absolute openxr_simulator.dll>`.
- QuickBoot clicks `Start Game`, waits for native loading readiness, loads the latest save or the named save, confirms the loading screen through the simulator and reports `world_ready` with fresh HUD frames.
- Scope validation uses automatic weapon sights. Do not treat trigger input as aiming and do not fire into the test scene. Equip one test weapon at a time, keep the input neutral, and solve that weapon's own hand position and orientation so its scope sits at the right eye. Weapon heights, scope relief and mounts differ between profiles, so never reuse one eye position for another sight. After alignment, move the simulator HMD a small amount left and right and compare the reticle with the eye line.
- Capture the actual stereo result through `from simxr import Sim` and `Sim.shot(path, eyes='both', eye_size=0, fmt='jpg')`. `screenshot.bmp` and `capture_preview.py` are mirror or window diagnostics and are not the primary scope evidence. `docs/capture-and-harness.md` documents the capture and controller harness (`tools/sim_harness/simxr.py`).
- A current shader validation album must never reuse pre-change eye captures. Store the current DLL/run identity with the images and leave a profile unverified when its weapon or attachment cannot be installed in the live fixture.
- Restore simulator pose and controller bytes after every capture, release all inputs, and close the owned game before switching or deploying.
