//! Real, model-matched CoCo boot and shared typed-symbol regression (#2138/#2135).
use super::*;
use emu198x_shell::{HeadlessScript, HeadlessSession, ScriptStep};
use std::path::PathBuf;
fn boot(
    model: Model,
    name: &str,
    expected_crc: u32,
    hardware: emu198x_common_tandy_coco::CocoHardware,
) -> HeadlessSession<CocoRuntime, CocoSessionQueryProvider> {
    let dir = PathBuf::from(
        std::env::var_os("EMU198X_COCO_BOARD_ROM_DIR")
            .expect("directory with bas12.rom, bas13.rom and extbas11.rom"),
    );
    let basic = std::fs::read(dir.join(name)).expect("identified Color BASIC");
    let extended =
        std::fs::read(dir.join("extbas11.rom")).expect("identified Extended Color BASIC");
    assert_eq!(basic.len(), 8192);
    assert_eq!(extended.len(), 8192);
    assert_eq!(
        crc32(&basic),
        expected_crc,
        "MAME model-matched Color BASIC identity"
    );
    assert_eq!(
        crc32(&extended),
        0xA82A_6254,
        "MAME Extended Color BASIC 1.1 identity"
    );
    let mut firmware = FirmwareSet::new();
    firmware.push(emu198x_shell::FirmwareImage::new(
        crate::COCO_COLOR_BASIC_ROM_ID,
        &basic,
    ));
    firmware.push(emu198x_shell::FirmwareImage::new(
        crate::COCO_EXTENDED_BASIC_ROM_ID,
        &extended,
    ));
    let runtime = CocoRuntime::from_firmware(model, &firmware).expect("matched original ROMs");
    assert_eq!(runtime.machine().hardware(), hardware);
    let mut session = HeadlessSession::new_with_query_provider(
        runtime,
        model.frame_ticks(),
        CocoSessionQueryProvider,
    );
    session
        .wait_for_boot(100)
        .expect("real firmware reaches OK");
    // As in the existing CoCo ROM tests: the visible prompt precedes keyboard readiness.
    session
        .run_frames(30)
        .expect("firmware settles at its input loop");
    session
}
fn type_and_read(
    session: &mut HeadlessSession<CocoRuntime, CocoSessionQueryProvider>,
    text: &str,
) -> Vec<String> {
    HeadlessScript {
        steps: vec![ScriptStep::TypeString {
            text: text.into(),
            hold_frames: Some(8),
            settle_frames: Some(60),
        }],
    }
    .execute(session)
    .expect("shared keyboard typing");
    let lines = session
        .query("screen.text.lines")
        .expect("text lines")
        .value;
    lines
        .as_array()
        .expect("lines")
        .iter()
        .map(|v| v.as_str().expect("line").trim().to_owned())
        .collect()
}
fn run(
    model: Model,
    name: &str,
    expected_crc: u32,
    hardware: emu198x_common_tandy_coco::CocoHardware,
) {
    let mut session = boot(model, name, expected_crc, hardware);
    let lines = type_and_read(&mut session, "PRINT 7*6\nPRINT 7+6\nPRINT MEM\n");
    let text: Vec<_> = lines.iter().map(String::as_str).collect();
    assert!(
        text.contains(&"42") && text.contains(&"13"),
        "real BASIC must evaluate both typed symbols: {text:?}"
    );
    assert!(
        text.contains(&"24871"),
        "both boards leave Extended Color BASIC 32 KiB to use: {text:?}"
    );
    assert!(!text.iter().any(|s| s.contains("ERROR")), "{text:?}");
}
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.2 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn coco1_real_basic_boots_and_evaluates_typed_print() {
    run(
        Model::Coco1Ntsc,
        "bas12.rom",
        0x5436_8805,
        emu198x_common_tandy_coco::CocoHardware::Coco1,
    );
}
/// Color BASIC 1.3 sets the SAM's page bit on this board, which must not move
/// the processor's RAM away from the display's (emu198x#3148).
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.3 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn coco1_boots_color_basic_1_3_and_evaluates_typed_print() {
    run(
        Model::Coco1Ntsc,
        "bas13.rom",
        0xD8F4_D15E,
        emu198x_common_tandy_coco::CocoHardware::Coco1,
    );
}
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.3 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn coco2_real_basic_boots_and_evaluates_typed_print() {
    run(
        Model::Coco2Ntsc,
        "bas13.rom",
        0xD8F4_D15E,
        emu198x_common_tandy_coco::CocoHardware::Coco2,
    );
}

/// Writes `$55` to `$4000` and `$AA` to `$C000` in the all-RAM map, and leaves
/// what `$4000` then holds in `$5FFF`: `$55` (85) if they are separate bytes,
/// `$AA` (170) if they are the same one.
const ALL_RAM_PROBE: [u8; 27] = [
    0x1A, 0x50, // ORCC #$50
    0xB7, 0xFF, 0xDF, // STA $FFDF: TY set
    0x86, 0x55, 0xB7, 0x40, 0x00, // $55 -> $4000
    0x86, 0xAA, 0xB7, 0xC0, 0x00, // $AA -> $C000
    0xF6, 0x40, 0x00, // LDB $4000
    0xF7, 0xFF, 0xDE, // STB $FFDE: TY clear
    0xF7, 0x5F, 0xFF, // STB $5FFF
    0x1C, 0xAF, // ANDCC #$AF
    0x39, // RTS
];
/// Radio Shack's own test for a 64 KiB machine, from "TRS-80 Technical Bulletin"
/// CC:19 (1983), p. 2. It drives PIA0 PB6 low and reads the RAM-size sense.
const RADIO_SHACK_MEMORY_TEST: &str = "NEW\n\
    110 IF MEM<16000 THEN PRINT \"LESS THAN 32K\":END\n\
    120 FOR X=16000 TO 16013\n\
    130 READ Y:POKE X,Y:NEXTX\n\
    140 DEFUSR0=16000\n\
    150 A=USR0(0)\n\
    160 IF A THEN PRINT \"32K\" ELSE PRINT \"64K\"\n\
    170 END\n\
    180 DATA 198,191,247,255,2,246,255,34,196,4,79,126,180,244\n\
    CLS:RUN\n";
fn size_memory(
    model: Model,
    name: &str,
    expected_crc: u32,
    hardware: emu198x_common_tandy_coco::CocoHardware,
    radio_shack: &str,
    probe: &str,
) {
    let mut session = boot(model, name, expected_crc, hardware);
    let text = type_and_read(&mut session, RADIO_SHACK_MEMORY_TEST);
    assert!(text.iter().any(|line| line == radio_shack), "{text:?}");

    for (addr, value) in (0x6000..).zip(ALL_RAM_PROBE) {
        ScriptStep::PokeByte { addr, value }
            .execute(&mut session)
            .expect("poke the probe");
    }
    let text = type_and_read(&mut session, "CLS:EXEC 24576:PRINT PEEK(24575)\n");
    assert!(text.iter().any(|line| line == probe), "{text:?}");
}
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.2 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn coco1_has_32k_of_ram_in_the_all_ram_map() {
    size_memory(
        Model::Coco1Ntsc,
        "bas12.rom",
        0x5436_8805,
        emu198x_common_tandy_coco::CocoHardware::Coco1,
        "32K",
        "170",
    );
}
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.3 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn coco1_with_color_basic_1_3_has_32k_of_ram_in_the_all_ram_map() {
    size_memory(
        Model::Coco1Ntsc,
        "bas13.rom",
        0xD8F4_D15E,
        emu198x_common_tandy_coco::CocoHardware::Coco1,
        "32K",
        "170",
    );
}
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.3 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn coco2_has_64k_of_ram_in_the_all_ram_map() {
    size_memory(
        Model::Coco2Ntsc,
        "bas13.rom",
        0xD8F4_D15E,
        emu198x_common_tandy_coco::CocoHardware::Coco2,
        "64K",
        "85",
    );
}

/// BASIC's own PMODE 4 in both colour sets, through the real ROMs to the signal.
#[test]
#[ignore = "FIXTURE: needs Color BASIC 1.3 and Extended Color BASIC 1.1 in EMU198X_COCO_BOARD_ROM_DIR"]
fn pmode_4_asks_for_the_board_burst_only_in_the_buff_set() {
    use emu198x_common_tandy_coco::ColourBurst;
    for (set, expected) in [(1, ColourBurst::Board), (0, ColourBurst::Vdg)] {
        let mut session = boot(
            Model::Coco2Ntsc,
            "bas13.rom",
            0xD8F4_D15E,
            emu198x_common_tandy_coco::CocoHardware::Coco2,
        );
        type_and_read(
            &mut session,
            &format!("10 PMODE4,1:PCLS:SCREEN1,{set}\n20 GOTO 20\nRUN\n"),
        );
        let bursts = session.machine().machine().beam_colour_bursts();
        assert!(bursts.iter().all(|&burst| burst == expected), "set {set}");
        let frame = session.latest_frame().expect("frame");
        let signal = frame.signal.as_ref().expect("composite signal");
        assert_eq!(signal.codes.len() * 4, frame.pixels.len());
    }
}
