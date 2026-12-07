# AGENTS.md

Instructions for coding agents working on **CyberpunkVR Port**. `README.md` is the player-facing description of
features and controls; this file holds the technical context an agent needs and the README leaves out. Read the
README before changing behaviour players can see.

## Project Overview

CyberpunkVR Port is a full 6DoF VR mod for Cyberpunk 2077 **2.5** (PC, Windows only). Upstream:
<https://github.com/dariulone/cyberpunk-vr-port> (git remote `upstream`).

**This repository is a fork**, `phoennx/cyberpunk-vr-port` (git remote `origin`). The owner adds and changes features
here, plays them, and may propose the ones that work to the original project as pull requests. Every change must
therefore stay small and self-contained enough to become a clean upstream PR. The branch rules that make this possible
are in *Fork Workflow* below; follow them for every change.

It ships as one native DLL (`cyberpunkvrport.dll`) started by its own loader (`bin\x64\XINPUT9_1_0.dll`), plus a
WolvenKit archive, TweakDB records, shaders and config.

**Architecture.** The DLL is built from two halves that link into the same binary while the C++ code is migrated to
Rust (`docs/rust-migration-plan.md`):

- **Rust** (`rust/`, a Cargo workspace): most new code. The C++ half links it as the staticlib `cvr_rust.lib` (crate
  `cvr-ffi`).
- **C++** (`src/`, `include/`): render hooks, stereo, frame generation, overlay, Lua host... still waiting for their
  Rust port.

**Key technologies.** Rust 1.93.0 (pinned), C++20 with MSVC x64, CMake ≥ 3.24, the RED4ext SDK (REDengine
reverse-engineered ABI), OpenXR, Direct3D 12, ImGui (F10 overlay and VR menu), rust-gpu for shaders (DXIL), MinHook,
FidelityFX, Streamline / DLSS. Game-side data uses WolvenKit archives, ArchiveXL `.xl` manifests, TweakXL YAML,
redscript and Cyber Engine Tweaks Lua.

### Repository map

| Path | What it holds |
|---|---|
| `rust/` | The Cargo workspace (`rust/Cargo.toml`, toolchain pinned in `rust/rust-toolchain.toml`). Run Cargo commands from here. |
| `rust/crates/cvr-*` | The port's crates. Each `lib.rs` header says what it owns: `cvr-loader` (the `XINPUT9_1_0.dll` loader), `cvr-engine` / `red4ext-abi` (the REDengine boundary), `cvr-rig` (VRIK), `cvr-body` (incl. the One-Euro hand filter), `cvr-camera`, `cvr-input`, `cvr-xr` (OpenXR), `cvr-render`, `cvr-gpu` (D3D12), `cvr-settings` (`vrport.ini`), `cvr-physhands`, `cvr-host`, `cvr-crt`, `cvr-nr-forwarder`, `cvr-probe`, `cvr-ffi` (`cvr_rust.lib`), `cvr-tool`. |
| `rust/crates/xtask` | Build, packaging and release (`cargo xtask ...`, alias in `rust/.cargo/config.toml`). |
| `rust/shaders` | The port's own shaders, written in Rust (rust-gpu), on a separate nightly pinned in `rust/shaders/rust-toolchain.toml`. The compiled DXIL is committed in `rust/crates/cvr-gpu/shaders`. |
| `rust/exported-data.txt`, `rust/exported-functions.txt` | Symbols the DLL exports by name for the tools (`CyberpunkVR_*`). |
| `src/`, `include/` | The C++ half. |
| `CMakeLists.txt`, `cmake/` | The C++ build, which also runs cargo (`cmake/RustStaticlib.cmake`). `cmake/RustBuildEmptySources.txt` lists C++ files whose code moved to Rust; `cmake/MainPendingRust.txt` lists C++ files still waiting for their port. |
| `mods/` | Game-side data shipped in the package: `archive/` (archives and `.xl` manifests), `tweaks/` (TweakDB YAML), `config/` (`UserSettings.json` preset, input XML, `CyberpunkVR_*.ini` grip poses), `redscript/`, `cet/` (Lua, also the source of logic tested by `tools/`), `resources/`. |
| `externals/` | Third-party code and git submodules (RED4ext.SDK, MinHook, FidelityFX, Streamline...). `externals/patches/` holds the patches `cargo xtask sdk` applies to the pinned RED4ext SDK. **Never edit vendored code in place.** |
| `tools/` | Test harnesses and research tools, one folder per area (`weapon_tests`, `vrik_tests`, `single_pass_tests`, `quickboot_tests`, `sim_harness`, `patchday`...). |
| `docs/` | Engineering notes: reverse-engineering findings (`cp2077-*`), dated investigations, runbooks (`patchday-runbook.md`, `capture-and-harness.md`) and plans. Some are in Russian. |
| `scripts/` | PowerShell deploy and packaging helpers (`deploy_plugin.ps1`, `build_dist.ps1`...). |
| `notes/` | Asset and pipeline notes. |
| `AGENTS.md`, `FORK_FEATURES.md` | **Fork only**, on the fork's `main`: this file, and the list of every feature or fix the fork added (setting, default, live-test state). Never part of an upstream PR. |

### Working in the Cargo workspace

The workspace is a monorepo of small crates; this single root `AGENTS.md` covers all of them.

- Find the owning crate from its `lib.rs` header before adding code; put new logic in the matching `cvr-*` crate.
- Build or test one crate at a time with `-p <crate>`; there is no need to build the whole workspace for a change.
- `cvr-ffi` is the glue the C++ half links. Its `mechanics` code only compiles with features:
  `cargo check -p cvr-ffi --features plugin,vrik`.
- Shared state between Rust and C++ (exported variables, settings names) must stay in agreement on both sides.

## Setup Commands

The toolchain is Windows-only. Required:

- Visual Studio Build Tools with the C++ (MSVC x64) workload.
- CMake ≥ 3.24.
- Rust via rustup. The pinned toolchain (1.93.0, `x86_64-pc-windows-msvc`, with clippy and rustfmt) installs itself
  from `rust/rust-toolchain.toml` on the first cargo call. Shaders need the nightly pinned in
  `rust/shaders/rust-toolchain.toml`, which `cargo xtask shaders` selects by itself.
- Python 3 with `lupa` for the Lua-backed test scripts in `tools/` (the docs use `py -3.13`).
- Git submodules: `git submodule update --init --recursive` after cloning.
- Remotes: `origin` = the fork, `upstream` = `https://github.com/dariulone/cyberpunk-vr-port.git`. Add `upstream` if
  it is missing: `git remote add upstream https://github.com/dariulone/cyberpunk-vr-port.git`.

Environment notes:

- On some machines `cargo` (`%USERPROFILE%\.cargo\bin`) and `cmake` are not on the default shell `PATH`; prepend them
  instead of assuming they are missing.
- The first CMake configure fetches OpenXR, ImGui, pugixml, yaml-cpp and redscript, so it needs network access.
- If the machine lacks MSVC, CMake or Rust, say so instead of guessing that a change compiles. Do not install
  toolchains or start long builds without asking.

## Development Workflow

There is no dev server or hot reload: the product is a DLL loaded by the game. The loop is *edit → unit test → build →
deploy → in-game check*, and every step after the unit tests is expensive, so do as much as possible statically.

```powershell
cd rust
cargo test -p cvr-settings            # the crate you changed
cargo check -p cvr-ffi --features plugin,vrik
cargo xtask build --build-dir <abs path to build tree> --config Release
```

- **Rust first.** New logic goes into a `cvr-*` crate. Touch the C++ half only for code that has not been ported yet.
- **Settings.** A new option lives in `cvr-settings` (parsed from `vrport.ini`; its default is set in the settings
  struct in code, e.g. `live_controls_block.rs`, because `vrport.ini` is written on the player's machine). Keep the
  C++ mirror in `include/Core/LiveControls.hpp` in step while it exists, and make the option reachable from the VR menu
  / F10 overlay. A new gameplay option is **off by default** (or at a neutral value), so the game behaves as upstream
  when it is left alone.
- **New exports.** When Rust defines a new `#[no_mangle]` export, add a line to `rust/exported-functions.txt` or
  `rust/exported-data.txt`.
- **Shaders.** After touching `rust/shaders`, run `cargo xtask shaders --check` and commit the regenerated DXIL under
  `rust/crates/cvr-gpu/shaders`.
- **Engine addresses.** Addresses and layouts change between game patches. Never hard-code a new address without the
  pattern or check the rest of the code uses; `docs/patchday-runbook.md` describes how addresses move to a new game
  build.

## Fork Workflow

The fork uses four kinds of branches. Follow this layout for every change, without exception.

| Branch | Starts from | Role |
|---|---|---|
| `main` | upstream's `main` + fork-only commits | Mirror of upstream plus the fork-only files (`AGENTS.md`, `FORK_FEATURES.md`). No feature code. |
| `features/<name>` | **`upstream/main`** | One feature or fix per branch. Never contains `AGENTS.md` or `FORK_FEATURES.md`, so it can become an upstream PR as is. |
| `all-features` | `main` | Every `features/*` branch merged together. **This is the branch the owner builds and tests on their PC.** |
| `old/*` | — | Archived branches from before upstream 0.2.8. Do not touch them unless asked. |

### Starting a change

```powershell
git fetch upstream
git switch -c features/<short-kebab-name> upstream/main
```

- Branch from `upstream/main`, **never from the fork's `main`**. That is what keeps `AGENTS.md`, `FORK_FEATURES.md`
  and other fork-only files out of the branch, so it can be opened as a clean PR against the original project.
- Because the branch does not contain this file, read the rules from `main` when needed: `git show main:AGENTS.md`.
- One feature or fix per branch. Keep commits limited to that feature: no unrelated refactoring, reformatting or local
  tooling.
- Wait for the owner's go before writing code for a new idea; propose the approach first when it is not obvious.

### Collecting features in `all-features`

```powershell
git switch all-features                  # first time: git switch -c all-features main
git merge --no-ff features/<name>
```

- Merge every finished `features/*` branch into `all-features`, so a new feature never replaces the previous one in
  the build being played. Build and deploy from `all-features`.
- Never reset, rebase or force-push `all-features`. Fix a feature on its own `features/*` branch, then merge it again.
- When two features touch the same lines, resolve the conflict in the merge commit on `all-features` and keep both
  behaviours.
- Update `FORK_FEATURES.md` on `main` for each new feature (option, menu location, default, live-test state, what it
  touches), then merge `main` into `all-features`.

### Pulling an upstream update

When the original project publishes a new version:

```powershell
git fetch upstream
git switch main;          git merge upstream/main
git switch all-features;  git merge main
```

1. Merge `upstream/main` into `main`, then `main` into `all-features`. Resolve conflicts by keeping upstream's change
   and the fork feature's behaviour; if that is not possible, stop and ask.
2. **Overlap check — always report it to the owner.** Compare the new upstream commits with every fork feature
   (`FORK_FEATURES.md` and the `features/*` branches). Tell the owner when the modder has added a feature the fork
   already has, or something close to it: same behaviour, same setting name or same code path. Name the fork branch,
   the upstream commit and what overlaps, and ask whether to keep, adapt or drop the fork's version. Never drop or
   rewrite a fork feature on your own. Also mention upstream changes that touched the same code as a fork feature
   without a conflict, since the merge may have changed its behaviour.
3. Re-run the tests of every crate a fork feature touches before building `all-features`.
4. Update `AGENTS.md` on `main` when the merge made something in it wrong or incomplete (a new crate, command,
   setting, file path, loader name, toolchain version or build step). Commit it on its own and say so.
5. A `features/*` branch that is about to become a PR can be rebased onto the new `upstream/main` (it has not been
   shared upstream yet). Once a PR is open, merge `upstream/main` into it instead of rebasing.

### Upstream pull requests

- Open the PR from `features/<name>` to `dariulone/cyberpunk-vr-port:main` only when the owner asks, and only for a
  feature they confirmed works in game.
- Check that the branch diff against `upstream/main` contains only that feature: `git diff upstream/main...features/<name> --stat`.

## Testing Instructions

Run the tests next to the code you changed. There is no coverage requirement, but add or update tests for pure logic
you touch.

### Rust unit tests

```powershell
cd rust
cargo test -p <crate>                 # e.g. cvr-rig, cvr-body, cvr-input, cvr-render, cvr-settings, cvr-xr
cargo test -p cvr-input chord         # only tests whose name contains "chord"
```

- The workspace has a few hundred `#[test]`s, in `#[cfg(test)]` modules or a `tests.rs` beside the code. Pure logic in
  `cvr-rig`, `cvr-body`, `cvr-input`, `cvr-render` and `cvr-settings` is tested without the game.
- `cvr-ffi`'s `mechanics` tests cannot link on their own; use `cargo check -p cvr-ffi --features plugin,vrik`.

### Lint

- `cargo clippy -p <crate>`. Clippy is not clean upstream (as of 0.2.7, `red4ext-abi` had one error in
  `src/function.rs`, which stops clippy for every crate depending on it, and `cvr-body` many findings). Do not add new
  findings in the code you write, and do not fix unrelated existing ones in a feature change.

### Python / Lua tests

```powershell
py -3.13 -B tools/weapon_tests/test_grip_arc.py
```

Each `tools/*_tests` script runs directly. Several load the Lua sources from `mods/cet` through `lupa`.

### C++ test executables

Some `tools/*_tests` folders have their own `CMakeLists.txt` with `ctest` targets (for example `analog_input_tests`
also checks the Rust implementation for bit-for-bit parity with C++). After the main project has been configured:

```powershell
cmake -S tools/vrik_tests -B build/vrik-tests
cmake --build build/vrik-tests --config Release
ctest --test-dir build/vrik-tests -C Release --output-on-failure
```

### In-game validation

In-game validation is expensive (build, deploy, launch, load a save). Do the static work first: find the exact
engine function or hook point and check it before proposing a build. Live probes come last; follow *VR live
validation* under *Debugging and Troubleshooting*.

## Code Style

### Simple and optimized code

This code runs inside the game's frame loop at VR frame rates (90 Hz and more, per eye). Every change must be **simple
and optimized**:

- Write the smallest change that does the job. Prefer a direct, readable implementation over abstractions, generic
  layers, configuration knobs or "future-proof" structure nobody asked for.
- Reuse the existing helpers, settings and patterns of the crate you are in instead of adding a parallel mechanism.
- No allocation, locking, logging, string formatting or file I/O on per-frame paths (pose, render, input hooks) unless
  it is unavoidable; compute once and cache, and log only on change or with a bounded counter.
- Do not add a filter, a delay or a retry loop to hide a problem: find its cause.
- Keep pure logic in small functions with no engine access, so it can be unit-tested.
- Remove dead code and debug probes before committing.

### Conventions

- **Do not run `cargo fmt` on the workspace.** There is no `rustfmt.toml` and the code is written to about 120
  columns, so a workspace format would rewrite thousands of lines. Match the surrounding style by hand, or format only
  the lines you wrote. The same line width applies to C++ and CMake.
- `unsafe_op_in_unsafe_fn` is denied (`rust/Cargo.toml`): every unsafe operation sits in its own `unsafe {}` block
  with a comment that says why it is sound.
- **A panic must never cross into the game.** Entry points the engine calls go through `cvr_host::guard::guard`
  (`rust/crates/cvr-host/src/guard.rs`); calls into game code use `cvr-engine`'s `guarded_call*` helpers. Release
  builds keep full debug info so tester dumps resolve; leave the profiles in `rust/Cargo.toml` alone.
- **Comments explain *why*** in plain sentences and name the files, settings or engine functions they depend on.
  Follow the existing tone.
- **Naming.** Crates are `cvr-<area>`; settings keys in `vrport.ini` are `xr_<snake_case>`; DLL exports and engine-side
  names are `CyberpunkVR_<PascalCase>`.
- **Line endings matter.** `.gitattributes` forces LF on the package's text data (`mods/config`, `mods/tweaks`, `.xl`
  manifests, the shader manifest) and marks `*.archive`, `*.ent`, `*.dtex`, `*.dxil` binary. Never re-save those with
  CRLF or let a tool rewrite a binary.
- **Overlay text is a printf format.** In `rust/crates/cvr-render/src/ui.rs`, `ui::tooltip(text)`, `ui::text`,
  `text_disabled`, `text_wrapped`, `text_colored` and `set_tooltip` go through the C runtime's formatter (ImGui slider
  formats such as `c"%.0f %%"` too). Every literal percent sign must be written `%%`, and text that is not yours (a
  path, an item name) goes in as a `%s` argument or through `ui::text_unformatted`. A lone `%` crashes the game
  (access violation in `ucrtbase.dll`) even when the tooltip is not hovered, because the VR menu records every
  tooltip of the page it mirrors. After adding UI text, grep it for a lone percent sign, e.g.
  `(^|[^%])%( |$|[^%sdfuixXcp.0-9lh+#*-])`.

## Build and Deployment

### Build

Run from `rust/`:

| Command | Result |
|---|---|
| `cargo xtask build [--build-dir DIR] [--config Release] [--vs-instance PATH]` | Configures (if the tree has no cache) and builds the full plugin: CMake for the C++ half, cargo for the Rust half, the pinned RED4ext SDK made inside the tree. |
| `cargo xtask dist [--version X.Y.Z] [--build-dir DIR] [--zip] [--force]` | Lays out the tester package under `dist\CyberpunkVRPort-<version>`. |
| `cargo xtask release --version X.Y.Z` | build + dist `--zip` + symbols zip. Releases are the maintainer's job. |
| `cargo xtask shaders [--check]` | Rebuilds the shaders to DXIL; `--check` compares with the committed files. |
| `cargo xtask sdk DIR` | Makes or checks the pinned RED4ext SDK. |

Gotchas:

- `xtask` configures new trees with the `Visual Studio 18 2026` generator (`rust/crates/xtask/src/release.rs`). With
  only VS 2022 installed, configure the tree once by hand with `-G "Visual Studio 17 2022" -A x64
  -DCVR_RUST_VRIK=ON -DCVR_RED4EXT_SDK_DIR=<tree>\framework-src\RED4ext.SDK`; `cargo xtask build` then reuses it.
- Pass `--build-dir` as an absolute path: xtask resolves it from the repo root, not from `rust/`.
- The packed `.archive` files are not in git, so `cargo xtask dist` stops at the end without them; everything else is
  laid out first.
- Never commit build outputs (`build/`, `dist/`, `rust/target/`).

### Deploy to a game install

- Build and deploy from `all-features`, the branch the owner tests.
- The installed layout is `<game>\cyberpunkvrport\` (DLL, settings in `config\vrport.ini`, log in
  `log\cyberpunkvrport.log`), started by `<game>\bin\x64\XINPUT9_1_0.dll` (`powrprof.dll` up to 0.2.5.9; the deploy
  script moves the old loader aside once).
- `scripts/deploy_plugin.ps1 -GameRoot <game> -BuildDir <build tree>` replaces only the DLL and the loader, keeps the
  previous DLL and the last log, and refuses to run while `Cyberpunk2077.exe` is open. Close the game first.
- Data a release changes (archives, shaders, tweaks, config) is not copied by that script; sync it from the official
  release package (`gh release download <version> -R dariulone/cyberpunk-vr-port`).
- **Never deploy to a game install you were not pointed at.**

### CI

There is no CI pipeline in this repository. The checks before a PR are the local ones listed under *Pull Request
Guidelines*.

## Security Considerations

- The DLL runs inside the game process with full privileges: a crash, a panic or a bad pointer takes the game down.
  Guard every engine entry point and every call into game code (see *Code Style*), and never pass untrusted text as a
  printf format.
- Never commit secrets, game files, saves, captures, crash dumps or logs that contain personal paths.
- Commits use the account `phoennx <75544623+phoennx@users.noreply.github.com>`; never put a personal e-mail address
  in commits, docs or requests to outside services.
- Do not edit vendored code in `externals/`; patches to the RED4ext SDK go in `externals/patches/`.

## Pull Request Guidelines

- **One feature or fix per pull request**, from its `features/<name>` branch, with no unrelated reformatting, CI files,
  local tooling or fork-only files in it.
- **Description:** what a player sees, which settings were added (and their defaults), and how it was tested (unit
  tests, harness, live).
- **Required checks:** `cargo test -p <crate>` for every crate you changed, no new clippy findings in your code,
  `cargo check -p cvr-ffi --features plugin,vrik` when you touched code it links, `cargo xtask shaders --check` when
  you touched shaders, and the `tools/` tests next to the code you changed.
- **Commit messages:** a short imperative summary of the change. Release commits on upstream's `main` read
  `X.Y.Z.W: short list of player-visible changes`. The version lives in `CMakeLists.txt` (`project(... VERSION ...)`)
  and `rust/Cargo.toml`; leave version bumps to the maintainer.
- Commit and push only when the owner asks; never force-push `main` or `all-features`.

## Debugging and Troubleshooting

### Logs and crashes

- The port's log is `<game>\cyberpunkvrport\log\cyberpunkvrport.log` (the run before it is
  `cyberpunkvrport.prev.log`).
- The game writes each crash to `%LOCALAPPDATA%\REDEngine\ReportQueue\Cyberpunk2077-<date>-...\`: `stacktrace.txt`
  (the exception and the address read), `report.txt`, and `Cyberpunk2077.dmp`.
- The fault is often in a system DLL (`ucrtbase.dll`, `ntdll.dll`) with no usable stack. Then read the dump's
  exception record, the registers and the faulting thread's stack, map every value that falls inside
  `cyberpunkvrport.dll` to an RVA, and resolve those RVAs with dbghelp (`SymFromAddr`, `SymGetLineFromAddr64`) against
  the `cyberpunkvrport.pdb` next to the deployed DLL in the build tree (check that the DLL hashes match). A register
  that points into `.rdata` names the string being formatted.
- Two identical reports in a row after a deploy point at the newest change: check it first.

### Hand and aim lag

Controller poses go through a velocity-adaptive One-Euro filter (`rust/crates/cvr-body/src/hand_filter.rs`, applied in
`rust/crates/cvr-xr/src/publish.rs`) before the VRIK solve; two-handed steering is in
`rust/crates/cvr-rig/src/vrik/two_hand.rs`, physical hands in `rust/crates/cvr-rig/src/vrik/physhands/`. When a
player reports hands that trail or feel smoothed, find which of these layers causes it before changing anything, and
do not stack another low-pass on top.

### Reverse engineering

- Prefer static analysis (byte decode, xrefs, vtable walks) to runtime probing.
- With ida-pro-mcp on the Cyberpunk 2077 database, **never call `decompile_function` or `disassemble_function`**: they
  crash IDA. Read raw bytes and decode them, and navigate with `get_xrefs_to`, `get_callers` and data reads. MCP calls
  can time out after about 1 s; check the connection before you assume a crash.
- The game's decompiled scripts (2.x) are readable in `https://codeberg.org/adamsmasher/cyberpunk` (clone it; the web
  view blocks scrapers).
- Write a finding down in `docs/` (dated file name, what was proven and how) when it will matter again.

### VR live validation

- A normal `launch_game` call only opens the launcher or executable. It is not the save autostart path.
- For an owned autostart, stop any existing `Cyberpunk2077.exe`, make the OpenXR Simulator active with
  `register-runtime.ps1` using the absolute `openxr_simulator.dll`, then run
  `py -3.13 -B tools/quickboot_tests/launch_to_save.py --timeout 300 --save <save> --simulator <absolute openxr_simulator.dll>`.
- QuickBoot clicks `Start Game`, waits for native loading readiness, loads the latest save or the named save, confirms
  the loading screen through the simulator and reports `world_ready` with fresh HUD frames.
- Capture the actual stereo result through `from simxr import Sim` and
  `Sim.shot(path, eyes='both', eye_size=0, fmt='jpg')`. `docs/capture-and-harness.md` documents the capture and
  controller harness (`tools/sim_harness/simxr.py`).
- Restore simulator pose and controller bytes after every capture, release all inputs, and close the owned game before
  switching or deploying.

## Additional Notes

- Upstream releases change engine hooks and settings often; after pulling one, re-run the tests of every crate a fork
  feature touches before building, and do the overlap check in *Fork Workflow*.
- Some docs and test READMEs are in Russian; read them as they are, and match the language of the file you edit.
