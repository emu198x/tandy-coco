# tandy-coco

A Tandy Color Computer ("CoCo") 1 and 2 emulator for macOS, Linux and Windows,
and the Rust crates it is built from: shared wiring, one crate for each board,
and a headless runtime, which you can also use on their own.

## Running the emulator

With [Homebrew](https://brew.sh/), on macOS or Linux:

```sh
brew install emu198x/tap/emu198x-tandy-coco
```

Or take an archive for macOS, Linux or Windows from the
[downloads page](https://emu198x.github.io/downloads/).

The Mac version is for Apple silicon, and is supported on macOS 15 and later.
The last version for Intel Macs is
[0.68.0](https://github.com/emu198x/tandy-coco/releases/tag/emu198x-tandy-coco-v0.68.0).

You supply the CoCo's own ROMs. Put Color BASIC in `~/.emu198x/roms/tandy-coco/`
as `bas13.rom` (or `bas12.rom`, `bas11.rom` or `bas10.rom`), and Extended Color
BASIC, if you have it, as `extbas11.rom` or `extbas10.rom`. MAME's `coco` and
`coco2b` sets work too, as zips or loose files under any name: known ROMs are
recognised by checksum. Then:

```sh
emu198x-tandy-coco --model coco2 --tape game.cas --autoload
```

`--cart`, `--disk`, `--bin` and `--snapshot` load the other media. `--help`
lists the rest, including scripts, screenshots and the headless checks.

### Artifact colours

Many American games draw in black and white in BASIC's `PMODE 4`, and count on
an NTSC television to turn the dots into red and blue. To see those colours,
start with `--video signal`, or choose Signal from the View menu. `--video
modern` shows them without the look of a picture tube. Every other display shows
the dots as they are, and so do screenshots.

On a real CoCo it was chance, each time you switched on, which dots came out red
and which blue, so many games ask you to press a key or the reset button if the
colour is wrong. Here they always start the same way. If a game looks wrong,
press F2 to swap them, or start with `--swap-artifact-colours`.

## The crates

| Crate | What it is | Registry |
|---|---|---|
| [`emu198x-common-tandy-coco`](https://github.com/emu198x/tandy-coco/tree/main/crates/emu198x-common-tandy-coco) | The shared wiring: MC6809, RAM and ROM map, two MC6821 PIAs, MC6883 SAM, keyboard, MC6847 video, cassette and a floppy controller | [crates.io](https://crates.io/crates/emu198x-common-tandy-coco) |
| [`emu198x-machine-tandy-coco-1`](https://github.com/emu198x/tandy-coco/tree/main/crates/emu198x-machine-tandy-coco-1) | The CoCo 1 board | [crates.io](https://crates.io/crates/emu198x-machine-tandy-coco-1) |
| [`emu198x-machine-tandy-coco-2`](https://github.com/emu198x/tandy-coco/tree/main/crates/emu198x-machine-tandy-coco-2) | The CoCo 2 board | [crates.io](https://crates.io/crates/emu198x-machine-tandy-coco-2) |
| [`emu198x-runtime-tandy-coco`](https://github.com/emu198x/tandy-coco/tree/main/crates/emu198x-runtime-tandy-coco) | The profile catalogue and the headless runtime wrapper | [crates.io](https://crates.io/crates/emu198x-runtime-tandy-coco) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The emulator here and Emu198x's browser players use
these crates.

## What it models

This is a whole machine, not a single chip. `emu198x-common-tandy-coco`
wires together:

- **CPU:** an MC6809.
- **Memory:** a mirrored 16 KiB Color BASIC ROM and SAM-backed paging over
  32 KiB of RAM on the CoCo 1 and 64 KiB on the CoCo 2. The CoCo 1 is a board
  with two banks of 16K chips. It has nothing extra to find: in the SAM's
  all-RAM map, the upper half repeats the lower.
- **I/O:** two MC6821 PIAs and the MC6883 SAM latches.
- **Video:** an MC6847 VDG, and the composite signal the board makes from it,
  which the window can decode as a television would.
- **Keyboard:** the matrix, with the joystick axes and the cartridge
  autorun.
- **Storage:** cassette, and a floppy controller (see below).

The two machine crates fix one physical board each, at compile time: its
memory decode and its video standard. Both boards run the VDG's own NTSC
frame of 262 lines at 60 Hz. A save from the wrong board is rejected.
`emu198x-runtime-tandy-coco` bridges the boards to the Emu198x shell and
writes its own save format, which starts with the marker `TCOCO`. It refuses
saves written by the Dragon emulator.

The crates take the Color BASIC ROM from the caller. None ships a ROM.

The crates model a CoCo 1 and a CoCo 2 as the source describes them, and a
64 KiB variant of the CoCo 2. The source does not distinguish chip
revisions, and I have not checked whether any revision behaves differently.

## Using it

```rust
use emu198x_machine_tandy_coco_1::{Coco1, ROM_SIZE};

// A 16 KiB ROM image. This one is blank; real Color BASIC goes here.
let rom = [0u8; ROM_SIZE];

let mut coco = Coco1::new(&rom);
let (report, frame_complete) = coco.run_frame(0);
```

Use `emu198x-machine-tandy-coco-2` for the CoCo 2. The API documentation is on
docs.rs for the
[CoCo 1 board](https://docs.rs/emu198x-machine-tandy-coco-1),
the [CoCo 2 board](https://docs.rs/emu198x-machine-tandy-coco-2),
the [shared wiring](https://docs.rs/emu198x-common-tandy-coco) and the
[runtime](https://docs.rs/emu198x-runtime-tandy-coco).

## How it is checked

Each row is a group of tests, in the crates' `tests/` directories or the
runtime's `src/`. The manufacturer's ROM is copyrighted, so tests that need
it are marked `#[ignore]` and do not run in CI. "MAME" means behaviour or
tables taken from MAME, which is an implementation, not a measurement of
hardware.

| Area | Checked against |
|---|---|
| Start-up with no manufacturer ROM | A guest ROM written for this project. It shows the 6809 fetches its reset vector, the VDG draws a frame from display RAM, and the machine runs; it does not show the real firmware boots. Both machine crates. |
| Board identity | The boards' own construction rules: each accepts only its memory model and video standard. The tests name no hardware source. Both machine crates. |
| Real Color BASIC boot | Color BASIC 1.2 and 1.3 on the CoCo 1, and 1.3 on the CoCo 2, each with Extended Color BASIC 1.1, identified by CRC-32 against MAME's set. The test types `PRINT 7*6`, `PRINT 7+6` and `PRINT MEM` and checks the answers. The ROMs are local files, so it is ignored by default. Runtime crate. |
| Saves, frames and audio | Frozen frames and audio from the original machine at commit `796fde9e0`, byte-identical to the older Dragon fixtures, with saves recaptured in the CoCo's own format. They record this code's behaviour; the fixture notes name no hardware source. Runtime crate. |
| Keyboard matrix | A source comment says MAME's `coco12.cpp` keyboard port gives the layout. No test is named. Shared wiring. |
| NTSC frame sync | A source comment says the FS rise follows MAME's `mc6847.cpp`, which gives line 248 counted from the top border. No test is named. Shared wiring. |
| SAM page bit | Motorola's SN74LS783/MC6883 and SN74LS785 data sheet: P1 picks a 32 KiB page only when the SAM is set for 64 KiB of RAM, and not in the all-RAM map. XRoar lets P1 page there too; I follow the data sheet, as MAME does. Shared wiring. |
| CoCo 1 RAM in the all-RAM map | Motorola's data sheet: with 16K chips the SAM puts out no A15. Radio Shack's own memory test, from *TRS-80 Technical Bulletin* CC:19 (1983), prints `32K` on the CoCo 1 and `64K` on the CoCo 2 with the real ROMs. Shared wiring and runtime crate. |
| Artifact colours | The colours come from the phase of the dots against the subcarrier, not from a table of patterns. The burst circuit follows Tandy's *Color Computer 2 Service Manual* (26-3026/3027, section 4.5), the voltages Motorola's MC6847 data sheet (1984) and the angle between the colour axes its MC1372 data sheet (1983). The one angle those leave open is measured from photographs of a CoCo 2 on a television. With that set, `SCREEN 1,0` gives grey and green, as *The Rainbow* described in June 1982, and a board without the circuit would give Tandy's "magenta and green". Shared wiring and runtime crate. |
| Shared-wiring unit tests | 86 tests in `src/lib.rs`, covering frames, keyboard rows and video. Where a comment names a source it is MAME, as in the two rows above; I have not catalogued the rest. Shared wiring. |
| Debug surface and snapshots | Disassembly through the 6809 spec crate, and a run-snapshot-restore round trip on a blank machine. These check this crate's own behaviour. Runtime crate. |

No test here compares the crates with a recording from a real CoCo.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Atandy-coco),
where this repository's issues carry the `chip:tandy-coco` label. This list
was last checked against it on 10 December 2026.

No accuracy bugs are open against this machine's own wiring. Two open issues
affect a CoCo and are listed under "Not modelled".

## Uncertainties

These are places where I don't know that the crates are right.

- **The disk controller.** The shared wiring keeps the DragonDOS floppy
  controller for now, and the saves keep a mounted VDK image. That is save
  coverage, not a claim that a CoCo has this hardware.
- **Exact artifact colours.** The hue is from phone photographs of one
  converted PAL CoCo 2, good to a few degrees at best, and the saturation is
  the MC1372's typical gain. A real set's tint and colour controls moved both.
- **A CoCo 1's artifact colours.** Its 1981 schematic has none of the CoCo 2's
  circuit for restoring the colour burst, so a television had no reference in
  `PMODE 4`. Owners still reported cyan and orange in 1982, so I show the CoCo
  2's colours. I have found no measurement of an early board.
- **Timing and audio against hardware.** The audio gains and the master tick
  frequency are named for XRoar in the source. Nothing in this repository records a
  comparison with a recording of a real CoCo.

- **A CoCo 1 told it has 64K chips.** A program can set the SAM for 64K chips
  on a board that has 16K ones. The chips then see strobes they weren't wired
  for, and I have no source for the result. The emulator keeps the same 32 KiB,
  repeated.
- **Writes over the ROM on a CoCo 1.** On an unmodified early board, a write to
  the ROM's addresses in the all-RAM map leaves the ROM driving the bus as well,
  so two bytes fight. The emulator stores the processor's byte.

## Not modelled

- **A 32K CoCo 1 with 64K chips in it.** Radio Shack's early 32K kits used 64K
  chips with faults in one half, and its later ones used good 64K chips
  (*TRS-80 Technical Bulletin* CC:19, 1983). Some owners got 64 KiB from them.
  This one never does.

The next two have open issues, and they change what a CoCo shows or does.

- **Artifact colours on a screen split between both bursts.** The receiver
  takes one colour reference for a whole frame. If a program shows `PMODE 4` in
  the buff set on part of the screen and another mode on the rest, solid colours
  are right everywhere, but fringes on the smaller part have the wrong hue.
  ([emu198x#158](https://github.com/emu198x/emu198x/issues/158))
- **Ten undocumented 6809 encodings.** Opcodes `10 8D` and `11 8D`, and the
  eight indexed postbytes that end in `A`, halt the 6809 core because the
  evidence does not settle them. The rest follow published measurements of
  real chips.
  ([emu198x#130](https://github.com/emu198x/emu198x/issues/130))

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use these crates on their own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which part is at fault before filing.

The most useful reports name the CoCo model and ROM version, include the
program or register sequence, and say what real hardware does and how you
know: a manual page, a recording, or a test from a suite.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

Each crate is versioned on its own and bumps only when it changes; see the
changelog in each crate's directory, such as
[the emulator's](https://github.com/emu198x/tandy-coco/blob/main/crates/emu198x-tandy-coco/CHANGELOG.md)
or the
[runtime's](https://github.com/emu198x/tandy-coco/blob/main/crates/emu198x-runtime-tandy-coco/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crates and publishes them. The emulator's tag builds its downloads and its
Homebrew formula.

Licensed GPL-2.0-or-later.
