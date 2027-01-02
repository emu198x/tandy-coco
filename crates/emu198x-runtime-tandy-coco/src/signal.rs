//! The composite signal a CoCo sends a television, for the shared receiver.
//!
//! In PMODE 4 a dot lasts half a cycle of the colour subcarrier, so a row of
//! alternate dots is a wave at the subcarrier's own frequency and a television
//! decodes it as colour. Nothing here looks at dot patterns. The runtime hands
//! over each pixel's luminance and chrominance with the phase of the
//! subcarrier, and the receiver in `emu198x-native-video` decodes them.
use emu198x_common_tandy_coco::ColourBurst;
use emu198x_motorola_vdg_6847::{
    TEXT_FRAMEBUFFER_HEIGHT, TEXT_TOP_BORDER_LINES, TEXT_VISIBLE_FRAMEBUFFER_WIDTH,
    VDG_NTSC_OVERSCAN_FRAMEBUFFER_HEIGHT, VDG_NTSC_OVERSCAN_FRAMEBUFFER_WIDTH,
    VDG_NTSC_OVERSCAN_VISIBLE_Y, VdgPalette,
};
use emu198x_shell::{SignalEncoding, SignalFrame, SignalTiming};
use std::sync::LazyLock;

/// The board divides its 14.31818 MHz crystal by four for both the VDG's clock
/// and the subcarrier, and doubles each dot in the frame, so a frame pixel is a
/// crystal cycle and a quarter of a subcarrier cycle.
const CARRIER_HZ: f64 = emu198x_motorola_vdg_6847::NTSC_PIXEL_CLOCK_HZ / 2.0;
/// A line is 228 subcarrier cycles. Because that is a whole number, every line
/// of every frame has the same phase and the colours stand still in columns.
const LINE_PIXELS: u32 = 912;
/// The frame's left edge, after horizontal sync and the back porch.
const FIRST_PIXEL: u32 = 134;

/// How far øA's modulator in the MC1372 leads øB's, in degrees: 85 to 115, and
/// typically 100 (Motorola, *Linear and Interface Integrated Circuits*, 1983,
/// p. 10-55). Tandy's CoCo 2 manual has øA lagging; I follow the maker.
const CHROMA_A_LEAD: f64 = 100.0;
/// Hue of a lone dot in an even column after the board's own burst, in degrees
/// from B-Y towards R-Y, with the VDG in the phase this runtime starts in.
///
/// The data sheets don't fix this angle. They allow the chroma outputs to run
/// 50 ns ahead of the luminance or 140 ns behind it, and 1 ns is 1.3 degrees.
/// It is measured instead, from photographs of *Donkey King* on a television
/// over composite, run by a PAL CoCo 2 converted to NTSC with the burst circuit
/// fitted (ilike8bits.com, 2023): six samples of the warm and cool colours lie
/// within 5 degrees of this axis. That implies a skew of 27 ns. After the VDG's own burst the same dots come out 100 degrees round,
/// at the "magenta and green" Tandy's manual gives for a board without the
/// circuit.
///
/// Which of the pair an even dot shows is chance on a real machine. MAME, XRoar
/// and VCC all start with even dots red, and so does this.
const EVEN_DOT_HUE: f64 = 115.0;

/// The MC6847's colours as it puts them out: typical luminance, øA and øB
/// voltages from Motorola, *MC6847/MC6847Y Video Display Generator* (1984),
/// with the chroma outputs measured from the bias at 1.5 V.
const COLOURS: usize = 11;
fn voltages(palette: &VdgPalette) -> [(u32, [f64; 3]); COLOURS] {
    let [green, yellow, blue, red, buff, cyan, magenta, orange] = palette.colours;
    [
        (palette.black, [0.72, 0.0, 0.0]),
        (green, [0.54, -0.5, -0.5]),
        (yellow, [0.42, 0.0, -0.5]),
        (blue, [0.65, 0.0, 0.5]),
        (red, [0.65, 0.5, 0.0]),
        (buff, [0.42, 0.0, 0.0]),
        (cyan, [0.54, -0.5, 0.0]),
        (magenta, [0.54, 0.5, 0.5]),
        (orange, [0.54, 0.5, -0.5]),
        (palette.text_background, [0.72, -0.5, -0.5]),
        (
            emu198x_motorola_vdg_6847::DEFAULT_VDG_CSS_BLACK,
            [0.72, 0.5, -0.5],
        ),
    ]
}

/// What the receiver makes of each colour: first after the VDG's own burst,
/// then after the board's, which turns every hue by the angle between them.
static LEVELS: LazyLock<Vec<[f32; 4]>> = LazyLock::new(|| {
    /// The MC1372's typical chroma gain, from the same page. The board's
    /// luminance gain is trimmed by hand, so the saturation is a calibration
    /// choice, not a measurement.
    const CHROMA_GAIN: f64 = 0.6;
    let colours = voltages(&VdgPalette::default());
    [0.0, -CHROMA_A_LEAD]
        .into_iter()
        .flat_map(|turn| {
            colours.map(|(_, [y, a, b])| {
                let axis = |degrees: f64| (degrees + turn).to_radians().sin_cos();
                let ((b_sin, b_cos), (a_sin, a_cos)) = (axis(0.0), axis(CHROMA_A_LEAD));
                [
                    // The luminance output falls as the picture gets brighter.
                    ((0.72 - y) / (0.72 - 0.42)) as f32,
                    (CHROMA_GAIN * (b * b_cos + a * a_cos)) as f32,
                    (CHROMA_GAIN * (b * b_sin + a * a_sin)) as f32,
                    0.0,
                ]
            })
        })
        .collect()
});

/// Encodes finished frames, keeping its buffer between them.
#[derive(Default)]
pub(crate) struct CompositeEncoder {
    codes: Vec<u16>,
    /// The VDG powered up on the other edge of its clock.
    pub(crate) colours_swapped: bool,
}

impl CompositeEncoder {
    /// Describe `visible`, the picture with its borders and one pixel per dot,
    /// at the size the runtime's RGBA frame has.
    pub(crate) fn encode(&mut self, visible: &[u32], bursts: &[ColourBurst]) -> SignalFrame<'_> {
        let colours = voltages(&VdgPalette::default());
        self.codes.clear();
        self.codes.resize(
            VDG_NTSC_OVERSCAN_FRAMEBUFFER_WIDTH * VDG_NTSC_OVERSCAN_FRAMEBUFFER_HEIGHT,
            0,
        );
        let (rows, _) = self
            .codes
            .as_chunks_mut::<VDG_NTSC_OVERSCAN_FRAMEBUFFER_WIDTH>();
        let rows = rows.iter_mut().skip(VDG_NTSC_OVERSCAN_VISIBLE_Y);
        let (lines, _) = visible.as_chunks::<TEXT_VISIBLE_FRAMEBUFFER_WIDTH>();
        for ((row, line), burst) in rows.zip(lines).zip(bursts) {
            let first = match burst {
                ColourBurst::Vdg => 0,
                ColourBurst::Board => COLOURS,
            };
            // Most neighbours are the same colour.
            let mut last = (0, first as u16);
            for (pair, &argb) in row.as_chunks_mut::<2>().0.iter_mut().zip(line) {
                if argb != last.0 {
                    let index = colours.iter().position(|&(colour, _)| colour == argb);
                    last = (argb, (first + index.unwrap_or(0)) as u16);
                }
                pair.fill(last.1);
            }
        }
        let swap = if self.colours_swapped { 180.0 } else { 0.0 };
        // An even dot is two pixels wide and the picture starts 120 pixels
        // into the frame, so this is the phase at the dot's middle.
        let even_dot = f64::from(FIRST_PIXEL + 121) / 4.0;
        let phase_cycles = ((reference_hue(bursts) + swap) / 360.0 - even_dot).rem_euclid(1.0);
        SignalFrame {
            field: None,
            encoding: SignalEncoding::Yuv {
                pal: false,
                separate_chroma: false,
            },
            timing: SignalTiming {
                pixel_hz: CARRIER_HZ * 4.0,
                carrier_hz: CARRIER_HZ,
                line_pixels: LINE_PIXELS,
                first_pixel: FIRST_PIXEL,
                first_line: 0,
                phase_cycles,
            },
            codes: &self.codes,
            levels: &LEVELS,
        }
    }
}

/// The hue of an even dot under the burst most of the picture's lines have.
///
/// The receiver takes one reference for a whole frame. Solid colours are right
/// on every line, because each code carries its own line's burst, but where a
/// program splits the screen between the two bursts, the fringes on the smaller
/// part have the larger part's hue.
fn reference_hue(bursts: &[ColourBurst]) -> f64 {
    let picture = bursts
        .iter()
        .skip(TEXT_TOP_BORDER_LINES)
        .take(TEXT_FRAMEBUFFER_HEIGHT);
    let board = picture
        .filter(|&&burst| burst == ColourBurst::Board)
        .count();
    if board * 2 >= TEXT_FRAMEBUFFER_HEIGHT {
        EVEN_DOT_HUE
    } else {
        EVEN_DOT_HUE + CHROMA_A_LEAD
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emu198x_motorola_vdg_6847::{
        TEXT_FRAMEBUFFER_WIDTH, TEXT_LEFT_BORDER_PIXELS, TEXT_VISIBLE_FRAMEBUFFER_PIXELS,
    };
    use std::f64::consts::TAU;

    /// The hue and saturation an ideal receiver finds halfway down a picture of
    /// one repeated PMODE 4 byte, worked out from the signal alone.
    ///
    /// This samples the voltage the way `signal.wgsl` does and averages it over
    /// whole subcarrier cycles well inside the picture.
    fn receive(byte: u8, lit: u32, burst: ColourBurst, colours_swapped: bool) -> (f64, f64) {
        let palette = VdgPalette::default();
        let mut visible = vec![palette.border; TEXT_VISIBLE_FRAMEBUFFER_PIXELS];
        for row in visible.as_chunks_mut::<TEXT_VISIBLE_FRAMEBUFFER_WIDTH>().0 {
            let picture = &mut row[TEXT_LEFT_BORDER_PIXELS..][..TEXT_FRAMEBUFFER_WIDTH];
            for (x, dot) in picture.iter_mut().enumerate() {
                if byte & (0x80 >> (x % 8)) != 0 {
                    *dot = lit;
                }
            }
        }
        let bursts = [burst; emu198x_motorola_vdg_6847::TEXT_VISIBLE_FRAMEBUFFER_HEIGHT];
        let mut encoder = CompositeEncoder {
            colours_swapped,
            ..CompositeEncoder::default()
        };
        let signal = encoder.encode(&visible, &bursts);
        let timing = signal.timing;
        let row = 131 * VDG_NTSC_OVERSCAN_FRAMEBUFFER_WIDTH;
        let (mut u, mut v) = (0.0, 0.0);
        let samples = 200 * 4..360 * 4;
        for sample in samples.clone() {
            let x = sample / 4;
            let pixel = f64::from(timing.first_pixel) + (sample as f64 + 0.5) / 4.0;
            let cycles = timing.phase_cycles + pixel * timing.carrier_hz / timing.pixel_hz;
            let (sin, cos) = (TAU * cycles).sin_cos();
            let level = signal.levels[usize::from(signal.codes[row + x])].map(f64::from);
            let voltage = level[0] + level[1] * cos + level[2] * sin;
            u += voltage * cos;
            v += voltage * sin;
        }
        let scale = 2.0 / samples.len() as f64;
        (
            v.atan2(u).to_degrees().rem_euclid(360.0),
            (u * scale).hypot(v * scale),
        )
    }

    fn close(actual: f64, expected: f64) -> bool {
        ((actual - expected + 180.0).rem_euclid(360.0) - 180.0).abs() < 1.0
    }

    #[test]
    fn alternate_buff_dots_make_red_and_blue_and_a_swap_exchanges_them() {
        let buff = VdgPalette::default().colours[4];
        for (byte, swapped, hue) in [
            (0xAA, false, 115.0),
            (0x55, false, 295.0),
            (0xAA, true, 295.0),
            (0x55, true, 115.0),
        ] {
            let (actual, saturation) = receive(byte, buff, ColourBurst::Board, swapped);
            assert!(close(actual, hue), "{byte:02X} {swapped}: {actual}");
            assert!(saturation > 0.5, "{byte:02X}: {saturation}");
        }
    }

    #[test]
    fn dots_with_no_subcarrier_component_stay_grey() {
        let buff = VdgPalette::default().colours[4];
        for byte in [0x00, 0xFF, 0x33, 0xCC] {
            let (_, saturation) = receive(byte, buff, ColourBurst::Board, false);
            assert!(saturation < 1e-6, "{byte:02X}: {saturation}");
        }
    }

    /// Tandy's CoCo 2 service manual says a board without the burst circuit
    /// makes these dots "magenta and green".
    #[test]
    fn the_vdgs_own_burst_turns_the_pair_magenta_and_green() {
        let buff = VdgPalette::default().colours[4];
        assert!(close(receive(0xAA, buff, ColourBurst::Vdg, false).0, 215.0));
        assert!(close(receive(0x55, buff, ColourBurst::Vdg, false).0, 35.0));
    }

    /// PMODE 4 with SCREEN 1,0: "One of the rectangles is gray and the other is
    /// medium green" (*The Rainbow*, June 1982).
    #[test]
    fn alternate_green_dots_make_green_and_grey() {
        let green = VdgPalette::default().colours[0];
        let (hue, strong) = receive(0xAA, green, ColourBurst::Vdg, false);
        assert!((200.0..250.0).contains(&hue), "{hue}");
        let (_, weak) = receive(0x55, green, ColourBurst::Vdg, false);
        assert!(strong > 2.5 * weak, "{strong} {weak}");
    }

    /// The dots move against the subcarrier, but the VDG's chroma outputs don't.
    #[test]
    fn swapping_leaves_the_vdgs_own_colours_alone() {
        for colour in VdgPalette::default().colours {
            let (hue, saturation) = receive(0xFF, colour, ColourBurst::Vdg, false);
            let (swapped, _) = receive(0xFF, colour, ColourBurst::Vdg, true);
            assert!(saturation < 1e-6 || close(hue, swapped), "{colour:08X}");
        }
    }
}
