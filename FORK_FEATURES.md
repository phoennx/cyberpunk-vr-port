# Fork features (phoennx)

This file lists everything this fork adds to CyberpunkVR Port (upstream:
[dariulone/cyberpunk-vr-port](https://github.com/dariulone/cyberpunk-vr-port)), branch by branch. Like `AGENTS.md`, it
exists only on the fork and never goes into an upstream PR.

State as of 2026-11-29, on top of upstream **0.2.6**.

## Branch layout

| Branch | Role |
|---|---|
| `main` | Upstream 0.2.6 + the fork-only files (`AGENTS.md`, this file). Every `feature/*` starts here. |
| `feature/<name>` | One feature or fix per branch, from `main`. Source of future upstream PRs (cherry-picked onto a clean branch from `upstream/main`). |
| `all-features` | Every feature from before 0.2.6 (without the three latest ones, see the table below). |
| `all-features-latest` | `all-features` + upstream 0.2.6 + every feature. **This is the build that is played and deployed.** |

Every new option is **off by default** (or at a neutral value): left alone, the game behaves as upstream does. They
are set in the F10 overlay and the VR menu, and saved in `cyberpunkvrport\config\vrport.ini`.

## Overview

| Branch | Option (`vrport.ini`) | Menu location | Default | Tested in game |
|---|---|---|---|---|
| `feature/weapon-hold-grip` | `xr_weapon_hold_grip` | Weapon holsters > *Hold grip to keep the weapon* | off | yes (pistol) |
| `feature/reload-trigger-grab` | `xr_reload_trigger_grab` | Physical reload > *Magazine and slide with the trigger* | off | yes |
| `feature/slide-grab-zone` | `xr_slide_grab_zone` | Physical reload > *Grab zone (slide, two hands)* | 100 % | yes |
| `feature/swap-jump-dash` | `xr_swap_jump_dash` | Controls > *Swap jump and dash* | off | pending |
| `feature/arm-length` | `xr_arm_length_cm` | Hand IK Calibration > *Arm length* | 0 cm | yes (except the 3rd commit, two-hand grip) |
| `feature/direct-two-hand-aim` | `xr_two_hand_direct` | Two-handed grip > *Aim between both hands* | off | yes |
| `feature/hand-smoothing-slider` | `xr_hand_smoothing` | Controls > *Hand smoothing* | 100 % | pending |
| `feature/cyberware-chord-support-grip` | — (fix) | — | — | pending |
| `feature/sprint-after-jump` | — (fix) | — | — | yes |
| `feature/sprint-two-hand-l3` | — (fix) | — | — | pending |

The first seven are in both `all-features` and `all-features-latest`; `sprint-after-jump`, `sprint-two-hand-l3` and
`hand-smoothing-slider` are only in `all-features-latest`. No upstream PR has been opened yet.

---

## Weapons and hands

### Keep the weapon while the grip is held — `feature/weapon-hold-grip`

**Option:** `xr_weapon_hold_grip` (off by default).

When on, a weapon drawn with the grip stays in the drawing hand only while that grip is held: opening the hand puts the
weapon away (the holster copy goes home, as a grip at the holster does).

- A draw released before the game's weapon arrives is put away as it arrives (within 3 s).
- A weapon taken from the weapon wheel stays until the grip is squeezed and released once.
- Nothing is put away when the grip was busy elsewhere (a throw wound up, the wheel, a belt grenade, a cigarette), in a
  scene or a vehicle, or when that grip just put the weapon back at a holster.
- Works with the immersive and the simple holsters.

Code: `cvr_settings::weapon_grip`, `HoldGrip` logic in `mechanics/holster.rs` (5 unit tests).

### Magazine and slide with the trigger — `feature/reload-trigger-grab`

**Option:** `xr_reload_trigger_grab` (off by default).

When on, the free hand's **trigger** (instead of its grip) takes a magazine (seated, dropped, from the belt or the
body), holds it until it is seated, and grabs and racks the slide or the bolt of every gun, as the few guns whose
config says `grabWith = "trigger"` already did.

- The grip near the gun is left to the two-handed hold, which a grip at the slide used to start by mistake.
- The slide and the magazine share one lock, so the squeeze that seated one does not take the other.
- With the aim hand free, its trigger is kept from the game (no aiming) while it is at the seated magazine, holds one,
  or is on the slide. In a two-handed hold the trigger keeps aiming and takes nothing.

Code: `cvr_settings::reload_grab`.

### Wider grab zone (slide and two-handed hold) — `feature/slide-grab-zone`

**Option:** `xr_slide_grab_zone`, 100 to 300 % (100 % by default = unchanged).

Each gun takes its slide within its own radius (`previewRadius` in `reload_data.json`: 5 cm on most guns, 5.5 to 8 cm
on a few), which is hard to hit. The slider multiplies that radius on every gun alike: the grab, the hand-pose
preview, the reach marker and the slide / magazine arbitration. A magazine nearer to the hand than the slide is still
taken first.

The second commit applies the same factor to the two-handed hold's radius (`CyberpunkVR_TwoHandRadius`, 6 cm): at
200 % the hold is taken from 12 cm. Code: `cvr_settings::slide_grab`, `reach_radius()` in
`cvr-rig/src/vrik/two_hand.rs`.

### Aim between both hands — `feature/direct-two-hand-aim`

**Option:** `xr_two_hand_direct` (off by default).

Upstream, the weapon hand's controller aims and the support hand only adds a steer, scaled by the leverage, with a 4°
deadzone, a 0.12 s low-pass and a 60° ceiling. With both hands side by side to look at the gun in profile, that
ceiling is passed and the gun stays pointed as if a stock held it.

When on, rifles, shotguns and precision rifles (classes 2 to 4) point **along the line from the weapon hand to the
support hand**, fully, every frame, as in other VR shooters. The weapon hand keeps the roll. The existing spring eases
the turn in and out as the hold closes and opens. Pistols are unchanged, as are the break radius, recoil and the
support-hand weld.

Code: `cvr_rig::two_hand_aim::direct_steer` (3 tests), `cvr_settings::two_hand_direct`.

### Arm length — `feature/arm-length`

**Option:** `xr_arm_length_cm`, -15 to +10 cm (0 by default).

The drawn hands sit a few centimetres ahead of the real ones: two fingertips touching in the room show as hands
sliding over each other. The existing *Reach scale* cannot fix that (it scales about the head). The slider moves each
hand **along its own axis**, from the wrist to the middle finger's knuckle, where `pose_hook.rs` builds the hand target
(`arm.rs` `shift_hand_along_fingers`). The arm, the held weapon, holsters, hand collision, blades and the wheel grab
follow; menus, the laser pointer and gestures stay on the real controllers.

- The first attempt (along the grip's -Z) was dropped after a live test: the hands moved up and down.
- The third commit (`6fa0c0d6`, not tested live yet): the two-handed hold also looks for the support hand where it is
  drawn; otherwise the foregrip caught it a few centimetres away from where it showed.

Code: `cvr_settings::arm_length`.

### Hand smoothing slider — `feature/hand-smoothing-slider`

**Option:** `xr_hand_smoothing`, 0 to 200 % (100 % by default = unchanged). Controls tab.

The hand filter (`cvr-xr/src/publish.rs`, `Filters::smooth`) follows each controller with a lag of about `1 / rate`:
~40 ms on pistols and rifles, ~50 ms on shotguns, ~100 ms on precision rifles. Those rates were only reachable one by
one in `vrport.ini`. The slider sets every class at once: each class's rate is divided by the percent. 50 % halves
every lag, **0 % turns the filter off**, 200 % doubles it. The per-class keys still work under it.

A follow-up fix (`04ab1c6f`): the `%` signs in the tooltip crashed the game (see *Overlay text is a printf format* in
`AGENTS.md`). Code: `cvr_settings::hand_smoothing::scaled_rate` (4 tests).

---

## Movement and controls

### Swap jump and dash — `feature/swap-jump-dash`

**Option:** `xr_swap_jump_dash` (off by default).

The game has no controller binding for either action in VR (the port makes both itself), so the game's *Key Bindings*
menu cannot trade them. When on, on foot:

- **right stick pushed up to the stop = jump**, held as long as the stick stays there (a held jump, a second push for
  the double jump);
- **A = dash**, on its press.

Wherever the dash is off (a car, a menu, the scanner, water, a device screen, a camera), with a popup up (the phone
takes A) and on a ladder, A and the stick keep their usual role. The on-screen prompts show the traded controls. Code:
`cvr_settings::jump_dash`, `cvr-rig` `xinput.rs`, `cvr-input` `prompts::chord_part`.

### The sprint survives a jump — `feature/sprint-after-jump`

**Fix, no option.** For players who sprint with the L3 click (`xr_sprint_mode` 1).

Before, every jump ended the sprint until the next click. Root cause in the game 2.5 scripts
(`locomotionTransitions`): `SprintEvents.OnEnter` sets `sprintInputLock` while `ToggleSprint` is held, and only an
update with `ToggleSprint` at 0 lifts it; holding L3 through the jump kept the lock.

L3 is now released for the whole jump; on landing the game resumes the sprint by itself and the port starts a fresh
press with a fresh give-up time. The sprint gesture moved into `cvr_input::sprint` (tested). Confirmed in game.

### A quick L3 click sprints with a two-handed weapon — `feature/sprint-two-hand-l3`

**Fix, no option.** Also contains the `cyberware-chord-support-grip` fix below (same lines).

In a two-handed hold the support hand always holds the left grip, so every L3 click started the cyberware chord (L3 +
left grip, `cvr-rig` `cyberware_chord.rs`), which claimed the click: no sprint with the weapon held. Now, while
`CyberpunkVR_TwoHandActive`, the chord owns the click only once it fired (held half a second); a quicker click is still
the sprint. Without a two-handed hold nothing changes.

Known leftover (pre-existing): with the grip held continuously, the chord fires only once per grab.

### The support hand keeps the weapon during the cyberware chord — `feature/cyberware-chord-support-grip`

**Fix, no option.**

The cyberware chord (left stick click with the left grip held) zeroed the left grip as soon as it claimed the click;
the two-handed hold reads that grip, so pressing the stick in while holding a long gun two-handed dropped the support
hand off the fore-end. While the two-handed hold is active the grip is now left as it is.

---

## Fork-only files on `main`

- `AGENTS.md`, rewritten for coding agents: repository map, build, tests, deploy, hand smoothing layers, the `%` rule
  for overlay text, reading a game crash, the fork's branch workflow.
- `FORK_FEATURES.md`: this file.
