//! The published dumps of the Color Computer firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `coco` and `coco2b`. `emu198x-shell` finds
//! a chip by them whatever its file is called, on its own or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{COCO_COLOR_BASIC_ROM_ID, COCO_EXTENDED_BASIC_ROM_ID, Model};

const BAS10: DumpPart = DumpPart::whole(
    "bas10.rom",
    0x2000,
    "1f08455cd48ce6a06132aea15c4778f264e19539",
);
const BAS11: DumpPart = DumpPart::whole(
    "bas11.rom",
    0x2000,
    "cecb7c24ff1e0ab5836e4a7a8eb1b8e01f1fded3",
);
const BAS12: DumpPart = DumpPart::whole(
    "bas12.rom",
    0x2000,
    "0f14dc46c647510eb0b7bd3f53e33da07907d04f",
);
const BAS13: DumpPart = DumpPart::whole(
    "bas13.rom",
    0x2000,
    "28b92bebe35fa4f026a084416d6ea3b1552b63d3",
);
const EXTBAS10: DumpPart = DumpPart::whole(
    "extbas10.rom",
    0x2000,
    "8aa58f2eb3e8bcfd5470e3e35e2b359e9a72848e",
);
const EXTBAS11: DumpPart = DumpPart::whole(
    "extbas11.rom",
    0x2000,
    "ad927fb4f30746d820cb8b860ebb585e7f095dea",
);

/// Newest first, as the file names are.
const KNOWN: &[KnownFirmware] = &[
    KnownFirmware::new(COCO_COLOR_BASIC_ROM_ID, &[BAS13]),
    KnownFirmware::new(COCO_COLOR_BASIC_ROM_ID, &[BAS12]),
    KnownFirmware::new(COCO_COLOR_BASIC_ROM_ID, &[BAS11]),
    KnownFirmware::new(COCO_COLOR_BASIC_ROM_ID, &[BAS10]),
    KnownFirmware::new(COCO_EXTENDED_BASIC_ROM_ID, &[EXTBAS11]),
    KnownFirmware::new(COCO_EXTENDED_BASIC_ROM_ID, &[EXTBAS10]),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::Coco1Ntsc | Model::Coco2Ntsc => KNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x2000, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
