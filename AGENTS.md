# Goal

Complete tasks correctly with minimal total Codex usage. Native 2.5D Rust game using Bevy (expected 0.20.1) and bevy_rapier3d. Protect gameplay quality, physics stability and low-end hardware performance.

## Workflow

- Start a fresh session with [START_HERE.md](START_HERE.md) for the game vision, current milestone, reading map and reusable development prompts. Reuse unchanged context on follow-ups.

- Before changing the clinic, movement or cameras, read the [black market and carry bible](docs/BLACK_MARKET_AND_CARRY_BIBLE.md), [onboarding and visual goals](docs/ONBOARDING_AND_VISUAL_GOALS.md), [movement and camera bible](docs/MOVEMENT_AND_CAMERA_BIBLE.md), [clinic layout and FPS bible](docs/CLINIC_LAYOUT_AND_FPS_BIBLE.md), [Office Blender handoff](docs/BLENDER_ASSET_HANDOFF.md), [FPS progress](docs/FPS_CLINIC_PROGRESS.md) and [future backlog](docs/FUTURE_IDEAS.md).

- Before gameplay or character work read the [core loop vision](docs/CORE_LOOP_VISION.md) and [patient design bible](docs/PATIENT_DESIGN_BIBLE.md).
- For character, tool and site art read the [low-poly art bible](docs/LOW_POLY_ART_BIBLE.md). The Main Menu embeds the version from the heading of [OP handover](docs/OP3D_PROGRESS.md). Extend `BODIES`, `DEFINITIONS`, `PROPS` and `REGISTRY` as described in [Add 3D content](docs/CODE_MAP.md#add-3d-content).
- Keep the 360P world and native HUD on separate layers. Route scene input through `camera::cursor_ray` and keep Rapier bodies paired with their rendered tools and props.
- Read [UI design principles](docs/UI_DESIGN_PRINCIPLES.md) and [archived tools](docs/ARCHIVED_TOOLS.md) first for OP and Exam changes.
- Keep `UNLIMITED_CASH` enabled in `src/op3d/mod.rs` for both debug and release until the user explicitly asks to disable it. Preserve the underlying save balance.
- Reuse current context. Consult docs/CODE_MAP.md when locating unfamiliar systems; verify relevant details against source.
- Use targeted symbol searches and bounded reads. Follow necessary callers, dependencies and scheduling; expand scope when correctness requires it.
- Avoid unrelated scans, repeated unchanged reads, generated files, target/, binary assets and dependency sources unless relevant. Keep tool output and explanations concise.
- Verify resolved crate versions for version-sensitive APIs; consult matching docs rather than guessing.
- Make the smallest complete change. Reuse existing systems; avoid cosmetic restructuring, speculative abstractions and unrelated edits.
- Modularize only to reduce coupling or recurring maintenance effort. No arbitrary file-size targets.
- Preserve physics, system ordering and unrelated user changes. No broad refactors, engine upgrades or new dependencies without approval.

## Validation

- For routine Rust changes: cargo check --locked --quiet --message-format=short --color never. Handle approved lockfile updates explicitly.
- Run relevant tests and formatting/runtime checks as needed. Preserve exit status; inspect full relevant errors if required. Never skip necessary validation to save tokens.
- Update the code map only when its information changes. Review the focused diff.
- Report changes, checks and unresolved issues briefly. Stop when done.
