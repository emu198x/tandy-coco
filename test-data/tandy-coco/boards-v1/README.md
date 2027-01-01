# Tandy CoCo board saves

The Tandy CoCo's own save format, and the frames and audio that continue
from it. `emu198x-runtime-tandy-coco` reads these in
`src/board_baseline_tests.rs`. All firmware, guest code and media are
project-owned synthetic inputs.

Per board (`coco1`, `coco2`):

- `<id>.state`: the saved runtime before three native frames. A CoCo save
  starts with the ASCII marker `TCOCO` and the layout version, now 2.
- `<id>.after.state`: the saved runtime after those three frames.
- `<id>.frames`: all pixels, dimensions and timestamps of the three frames.
- `<id>.audio`: the float audio sample bits of the three frames.

`boards_continue_identically` rebuilds each board from `control.rom`, runs the
recipe, and checks the live run and a run restored from `<id>.state` against
all four files. `wrong_profile_embedded_board_and_video_reject_atomically`
restores these saves into the wrong board.

## Where the frames and audio come from

The `.frames` and `.audio` files are the same bytes as the pre-split
fixtures in `test-data/dragon/board-split-v2/`, captured from the original
machine at `796fde9e0` and moved here with `git mv`. Only the `.state` files
were recaptured, in the new save format. Recapturing into a fresh directory
produced frames and audio that `cmp` showed byte-identical to the old ones
for both boards.

The four `.state` files were recaptured again on 19 December 2026, when tape
playback began restoring the blank tape before each recording. The recipe's
tape now sits in that blank lead-in where it had played 80 bits, so the
cassette's position and timer differ and the saves are a byte longer. Every
other byte is unchanged, and the frames and audio recaptured byte-identical.

The CoCo save dropped the fields only the Dragon filled. The saves written
by `emu198x-dragon` (versions 2 and 3 of the shared layout) are refused.

## Recapturing

```sh
EMU198X_TANDY_COCO_BOARD_CAPTURE=/path/to/new-directory \
  cargo test -p emu198x-runtime-tandy-coco --lib capture_board_states -- --ignored
```

The directory must not exist. Copy the four files per board into this
directory only if a save-layout change is meant. The frames and audio
should not change when the save format does.

## Files

- `coco1.after.state`: SHA-256 `6c34e842c7b05e962986286dbd0b496b0ac0fd8ab4e497efd7028d37755d1e6e`
- `coco1.audio`: SHA-256 `02a06ad3dfa698932916b53a45aca2602aa9d96714796a86eef10285d2778ebb`
- `coco1.frames`: SHA-256 `f7874dcfb8ccea07b3a0090ced25a2a950fd64ed98ee51a6082449494f534ed7`
- `coco1.state`: SHA-256 `c0849d23f2f42feed32e1db230bccddce22de23b3debeffc170d42ef163ba7a9`
- `coco2.after.state`: SHA-256 `c1373e6d1ed848d8019a590927cb402e689a9b6d14a68e6746d1467453c83e1c`
- `coco2.audio`: SHA-256 `02a06ad3dfa698932916b53a45aca2602aa9d96714796a86eef10285d2778ebb`
- `coco2.frames`: SHA-256 `f7874dcfb8ccea07b3a0090ced25a2a950fd64ed98ee51a6082449494f534ed7`
- `coco2.state`: SHA-256 `1c4ff0c21c47934b89bfa1e5f8bc47fbfe6c01aa51dd653f615be54f79d265a2`

## The control ROM

`control.rom` is this directory's own copy of the synthetic firmware the
Dragon fixtures were captured from, because the two families are heading for
separate repositories. It is byte-identical to
`test-data/dragon/board-split-v2/control.rom`. It freezes the original
synthetic input, including its obsolete reset vector; the recipe loads its
own guest through the program loader, so it never fetches that vector. It is
not produced by `test-data/synthetic-firmware/build-synthetic-firmware.py`.

- `control.rom`: SHA-256 `6ed1b1d1007c23d4d3d7e45d1669d9f9945c15c024138a8cc0242598342af293`

The saves retain a mounted VDK image, because the CoCo keeps the DragonDOS
disk controller for now. This is save coverage, not a claim that a CoCo has
that hardware.

## Rejected saves

`written-by-emu198x-dragon/coco2.state` is the old `coco2.state`, as
`emu198x-dragon` wrote it before the CoCo had its own format (version 2 of the
shared layout, no `TCOCO` marker).
`a_save_written_by_the_dragon_emulator_is_refused_and_changes_nothing` checks
that the CoCo runtime refuses it with a message naming the Dragon's emulator.
`a_dragon_board_save_is_refused_and_changes_nothing` does the same for
`written-by-emu198x-dragon/dragon32.state`, a copy of the Dragon 32's
`dragon32.state` from `test-data/dragon/board-split-v2/`, kept here so this
directory stands alone when the CoCo moves to its own repository.

- `written-by-emu198x-dragon/coco2.state`: SHA-256 `7668baf44eeabeb32ff3d3cf08f4475363adc107bcd5aa4116805c8e0363b798`
- `written-by-emu198x-dragon/dragon32.state`: SHA-256 `ee1bb9dbb2e6843758764c9cbac430a21fb116e4e215de66a610948aea25110e`

## The 6809 timing change

On 1 January 2027 the 6809 core moved each memory access to its documented bus
cycle. The guest's writes to the DAC now land one cycle later, so the `.state`,
`.after.state` and `.audio` files were recaptured. The frames are unchanged.
The saves from before are kept here, to prove that they still load and give the
same frames.

- `before-cpu-bus-timing/coco1.state`: SHA-256 `6cff650cbf6f3cd2e28e4c503e2cd8e5c4e7ec7ebbfeeb5787b650e90ab1828f`
- `before-cpu-bus-timing/coco2.state`: SHA-256 `128da86451847f9cafafc44abc391939985e38f263e3ece0573d84fd4257198a`
