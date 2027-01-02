# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.55.4](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.55.3...emu198x-common-tandy-coco-v0.55.4) - 2027-01-02

### Added

- swap PMODE 4's artifact colours with F2 or a flag
- record which colour burst each line of a CoCo picture follows

## [0.55.3](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.55.2...emu198x-common-tandy-coco-v0.55.3) - 2027-01-02

### Fixed

- give the CoCo 1 32 KiB of RAM, not 64 KiB
- ignore the SAM's page bit in the all-RAM map

## [0.55.2](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.55.1...emu198x-common-tandy-coco-v0.55.2) - 2027-01-01

### Fixed

- start the CoCo 1 with Color BASIC 1.3

## [0.55.1](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.55.0...emu198x-common-tandy-coco-v0.55.1) - 2027-01-01

### Fixed

- start a loaded program at its first instruction
- *(runtime)* start a new save version for the 6809's corrected bus timing

## [0.55.0](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.54.2...emu198x-common-tandy-coco-v0.55.0) - 2026-12-24

### Added

- [**breaking**] end support for Intel Macs

## [0.54.2](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.54.1...emu198x-common-tandy-coco-v0.54.2) - 2026-12-22

### Added

- recognise the CoCo's ROMs by checksum

## [0.54.1](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.54.0...emu198x-common-tandy-coco-v0.54.1) - 2026-12-19

### Fixed

- load cassette tapes that ended in ?IO ERROR

## [0.54.0](https://github.com/emu198x/tandy-coco/compare/emu198x-common-tandy-coco-v0.53.3...emu198x-common-tandy-coco-v0.54.0) - 2026-12-10

### Changed

- **Breaking:** the disk image type in this crate's API,
  `DragonDiskImage`, now comes from `format198x-dragon-data-dragon-disk`
  0.2.0, so callers need that version too. Its `to_vdk_bytes` returns a
  `Result` and refuses a geometry a VDK file cannot record.

## [0.53.3] - 2026-12-09

### Changed

- Give the CoCo its own save layout. The memory snapshot drops the Dragon 64's
  three reserved slots and the ACIA crystal remainder, and `CocoHardwareModel`
  serialises as `Coco` = 0 and `Coco64k` = 1. Saves written by `emu198x-dragon`
  are refused.
- Types take CoCo names: `DragonState` is `CocoState`, `DragonCore` is `CocoCore`,
  `DragonHardwareModel` is `CocoHardwareModel` (variants `Coco` and `Coco64k`),
  `DragonKey`, `DragonKeyboard`, `DragonBoard` and `DragonHardware` likewise, and
  the `DRAGON_*` constants are `COCO_*`. The DragonDOS controller and the
  PC-Dragon snapshot types keep their Dragon names. Saves are unchanged.

### Added

- Begin as a copy of `emu198x-common-dragon` 0.53.3, still carrying the Dragon
  hardware and the Dragon's type names until the CoCo split removes them.

### Removed

- Take out the cassette recorder (`CassetteRecording`, `CassetteDacRun` and the
  `CocoCore` and `CocoState` accessors for it). It only ever sampled the Dragon
  models, so a CoCo never filled it.
- Take the Dragon 32 and Dragon 64 out: the 64's ROM select, mode ROM and 6551
  ACIA with its serial queries and the `emu198x-mos-acia-6551` dependency, the
  `Dragon32`, `Dragon64Compat` and `Dragon64Mode` models, the Dragon boards'
  identities and the Dragon keyboard layout (`MatrixKey::from_dragon_key`).
  `DragonState::new` now builds an NTSC CoCo. Saves are unchanged: the CoCo
  models keep their wire values and the Dragon 64's places in the save layout
  stay, always empty.
