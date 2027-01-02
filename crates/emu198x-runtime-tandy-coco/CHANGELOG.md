# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.56.4](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.56.3...emu198x-runtime-tandy-coco-v0.56.4) - 2027-01-02

### Added

- swap PMODE 4's artifact colours with F2 or a flag
- show PMODE 4's red and blue on a signal display

## [0.56.3](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.56.2...emu198x-runtime-tandy-coco-v0.56.3) - 2027-01-02

### Fixed

- give the CoCo 1 32 KiB of RAM, not 64 KiB
- ignore the SAM's page bit in the all-RAM map

## [0.56.2](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.56.1...emu198x-runtime-tandy-coco-v0.56.2) - 2027-01-01

### Fixed

- start the CoCo 1 with Color BASIC 1.3

## [0.56.1](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.56.0...emu198x-runtime-tandy-coco-v0.56.1) - 2027-01-01

### Fixed

- *(runtime)* start a new save version for the 6809's corrected bus timing

## [0.56.0](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.55.0...emu198x-runtime-tandy-coco-v0.56.0) - 2026-12-24

### Added

- [**breaking**] end support for Intel Macs

## [0.55.0](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.54.3...emu198x-runtime-tandy-coco-v0.55.0) - 2026-12-22

### Added

- [**breaking**] move the runtime to shell 0.45

## [0.54.3](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.54.2...emu198x-runtime-tandy-coco-v0.54.3) - 2026-12-22

### Added

- recognise the CoCo's ROMs by checksum

## [0.54.2](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.54.1...emu198x-runtime-tandy-coco-v0.54.2) - 2026-12-20

### Fixed

- show both CoCo models in a 262-line NTSC frame

## [0.54.1](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.54.0...emu198x-runtime-tandy-coco-v0.54.1) - 2026-12-19

### Dependencies

- updated the following local packages: emu198x-common-tandy-coco, emu198x-machine-tandy-coco-1, emu198x-machine-tandy-coco-2

## [0.54.0](https://github.com/emu198x/tandy-coco/compare/emu198x-runtime-tandy-coco-v0.53.3...emu198x-runtime-tandy-coco-v0.54.0) - 2026-12-10

### Changed

- **Breaking:** `CocoRuntime::export_drive_vdk` returns
  `Result<Option<Vec<u8>>, String>` instead of `Option<Vec<u8>>`. Handle the
  error before the `Option`.
- Uses `format198x-dragon-data-dragon-disk` 0.2.0 and
  `format198x-dragon-data-dragon-pak` 0.2.0.

### Fixed

- Exporting a disk whose geometry a VDK file cannot record, such as one
  restored from a save state, is an error. It used to export a different disk.

## [0.53.3] - 2026-12-10

### Changed

- Give the CoCo its own save format. A save starts with the marker `TCOCO` and
  version 1, drops the Dragon 64 mode ROM, and records `Model` as `Coco1Ntsc` = 0
  or `Coco2Ntsc` = 1. Saves written by `emu198x-dragon` are refused, with a message
  saying they came from the Dragon's emulator. So are Dragon saves.
- Types take CoCo names: `DragonRuntime` is `CocoRuntime`,
  `DragonSessionQueryProvider` is `CocoSessionQueryProvider`, and `Model` variants
  are `Coco1Ntsc` and `Coco2Ntsc`. Saves, profile ids and query paths are unchanged.

### Added

- Begin as a copy of `emu198x-runtime-dragon` 0.53.3, still covering every
  Dragon and CoCo board until the CoCo split.
