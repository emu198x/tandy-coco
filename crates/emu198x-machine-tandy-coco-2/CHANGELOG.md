# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.4](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.54.3...emu198x-machine-tandy-coco-2-v0.54.4) - 2027-01-02

### Added

- swap PMODE 4's artifact colours with F2 or a flag

## [0.54.3](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.54.2...emu198x-machine-tandy-coco-2-v0.54.3) - 2027-01-02

### Fixed

- give the CoCo 1 32 KiB of RAM, not 64 KiB
- ignore the SAM's page bit in the all-RAM map

## [0.54.2](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.54.1...emu198x-machine-tandy-coco-2-v0.54.2) - 2027-01-01

### Fixed

- start the CoCo 1 with Color BASIC 1.3

## [0.54.1](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.54.0...emu198x-machine-tandy-coco-2-v0.54.1) - 2027-01-01

### Fixed

- *(runtime)* start a new save version for the 6809's corrected bus timing

## [0.54.0](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.53.6...emu198x-machine-tandy-coco-2-v0.54.0) - 2026-12-24

### Added

- [**breaking**] end support for Intel Macs

## [0.53.6](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.53.5...emu198x-machine-tandy-coco-2-v0.53.6) - 2026-12-22

### Added

- recognise the CoCo's ROMs by checksum

## [0.53.5](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.53.4...emu198x-machine-tandy-coco-2-v0.53.5) - 2026-12-19

### Dependencies

- updated the following local packages: emu198x-common-tandy-coco

## [0.53.4](https://github.com/emu198x/tandy-coco/compare/emu198x-machine-tandy-coco-2-v0.53.3...emu198x-machine-tandy-coco-2-v0.53.4) - 2026-12-10

### Changed

- Uses `emu198x-common-tandy-coco` 0.54.0, which takes its disk image type from
  `format198x-dragon-data-dragon-disk` 0.2.0. This crate's own API does not
  change.

## [0.53.3] - 2026-12-10

### Changed

- The CoCo 2 board's saved state follows the CoCo's own save layout. Saves written by
  `emu198x-dragon` are refused.
- First release under the `emu198x-machine-tandy-coco-2` name. Until now the crate was
  `machine-tandy-coco-2`, versioned with the Emu198x suite and unpublished.
- Types take CoCo names: the board alias `Dragon32` is `Coco2`, and the re-exported
  common types and `DRAGON_*` constants carry `Coco`/`COCO_` names.
