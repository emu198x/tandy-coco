# tandy-coco

The Tandy CoCo family: shared CoCo wiring, the CoCo 1 and 2 boards, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-tandy-coco`](crates/emu198x-common-tandy-coco) | [crates.io](https://crates.io/crates/emu198x-common-tandy-coco) |
| [`emu198x-machine-tandy-coco-1`](crates/emu198x-machine-tandy-coco-1) | [crates.io](https://crates.io/crates/emu198x-machine-tandy-coco-1) |
| [`emu198x-machine-tandy-coco-2`](crates/emu198x-machine-tandy-coco-2) | [crates.io](https://crates.io/crates/emu198x-machine-tandy-coco-2) |
| [`emu198x-runtime-tandy-coco`](crates/emu198x-runtime-tandy-coco) | [crates.io](https://crates.io/crates/emu198x-runtime-tandy-coco) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Tandy CoCo binary and the browser fleet.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
