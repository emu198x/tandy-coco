# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.68.5](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.68.4...emu198x-tandy-coco-v0.68.5) - 2027-01-02

### Added

- swap PMODE 4's artifact colours with F2 or a flag
- record which colour burst each line of a CoCo picture follows
- show PMODE 4's red and blue on a signal display

## [0.68.4](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.68.3...emu198x-tandy-coco-v0.68.4) - 2027-01-02

### Fixed

- give the CoCo 1 32 KiB of RAM, not 64 KiB
- ignore the SAM's page bit in the all-RAM map

## [0.68.3](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.68.2...emu198x-tandy-coco-v0.68.3) - 2027-01-01

### Fixed

- start the CoCo 1 with Color BASIC 1.3

## [0.68.2](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.68.1...emu198x-tandy-coco-v0.68.2) - 2027-01-01

### Fixed

- *(runtime)* start a new save version for the 6809's corrected bus timing
- start a loaded program at its first instruction

## [0.68.1](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.68.0...emu198x-tandy-coco-v0.68.1) - 2026-12-24

### Added

- [**breaking**] end support for Intel Macs

## [0.68.0](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.67.2...emu198x-tandy-coco-v0.68.0) - 2026-12-22

### Added

- [**breaking**] move the runtime to shell 0.45

## [0.67.2](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.67.1...emu198x-tandy-coco-v0.67.2) - 2026-12-22

### Added

- recognise the CoCo's ROMs by checksum

## [0.67.1](https://github.com/emu198x/tandy-coco/compare/emu198x-tandy-coco-v0.67.0...emu198x-tandy-coco-v0.67.1) - 2026-12-20

### Fixed

- show both CoCo models in a 262-line NTSC frame

## [0.67.0](https://github.com/emu198x/tandy-coco/releases/tag/emu198x-tandy-coco-v0.67.0) - 2026-12-19

### Changed

- The Tandy CoCo emulator now has its own releases, so a CoCo fix no longer
  waits for a release of all of Emu198x. `brew install emu198x/tap/emu198x-tandy-coco`
  still installs it.

### Fixed

- Cassette tapes load. In 0.54 to 0.66, BASIC stopped every `.cas` tape with
  `?IO ERROR` before it found the file's name.
- `--autoload` waits for a tape to finish loading before it types `RUN` or
  `EXEC`. BASIC stops the motor briefly mid-load, and a command typed then was
  lost.

Versions up to 0.66 were released with the rest of Emu198x. Their changes are in
[its changelog](https://github.com/emu198x/emu198x/blob/main/CHANGELOG.md).
