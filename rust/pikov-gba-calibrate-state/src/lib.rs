/// This crate is responsible for the "game" state of the GBA screen gamma measurement app.
///
/// It lives outside of the main binary to assist in testing.
///
/// The ultimate goal of this is to create a mapping of linear intensities to their corresponding
/// GBA channel values (5-bit color) so that outside of this app we can fit a gamma curve to it.
/// This will be helpful in
///
/// 1. Transferring art to/from the GBA.
/// 2. Converting from channel values to a 16-bit linear intensity for more accurate alpha blending.
///
/// See AppState for the various screens that the app is in and their transitions.

const NAME_LENGTH: usize = 28; // Chosen to fit the screen with a 1 tile buffer on either side.
const TOTAL_CALIBRATIONS: usize = 12;

/// This is what we end up storing in the save buffer slot.
#[repr(C)]
pub struct SaveState {
    // Name in ASCII. Can't use a String because there's no heap. Even if there was, we'd want all
    // the data today for saving to SRAM.
    pub name: [u8; NAME_LENGTH],
    // Value from 0 to TOTAL_CALIBRATIONS indicating how many of the values in calibrations have
    // been manually validated.
    pub progress: u8,
    pub calibrations: [Calibration; TOTAL_CALIBRATIONS],
}

pub enum CalibrationColor {
    Black,
    White,
    Previous(usize),
}

type CheckerGrid = (CalibrationColor, CalibrationColor);

/// Graph definition to know what selection to use for the next stage.
const CHECKER_GRIDS: [CheckerGrid; TOTAL_CALIBRATIONS] = [
    (CalibrationColor::Black, CalibrationColor::White), // 50% (16 = (0 + 32) / 2)
    (CalibrationColor::Black, CalibrationColor::Previous(0)), // 25% (8 = (0 + 16) / 2)
    (CalibrationColor::White, CalibrationColor::Previous(0)), // 75% (24 = (32 + 16) / 2)
    (CalibrationColor::Black, CalibrationColor::Previous(1)), // 12.5% (4 = (0 + 8) / 2)
    (CalibrationColor::Previous(0), CalibrationColor::Previous(1)), // 27.5% (12 = (16 + 8) / 2)
    (CalibrationColor::Previous(0), CalibrationColor::Previous(2)), // 62.5% (20 = (16 + 24) / 2)
    (CalibrationColor::White, CalibrationColor::Previous(2)), // 87.5% (28 = (32 + 24) / 2)
    (CalibrationColor::Black, CalibrationColor::Previous(3)), // 6.25% (2 = (0 + 4) / 2)
    (CalibrationColor::Previous(3), CalibrationColor::Previous(1)), // 18.75% (6 = (4 + 8) / 2)
    (CalibrationColor::Black, CalibrationColor::Previous(7)), // 3.125% (1 = (0 + 2) / 2)
    (CalibrationColor::Previous(3), CalibrationColor::Previous(7)), // 9.375% (3 = (4 + 2) / 2)
    (CalibrationColor::Previous(3), CalibrationColor::Previous(8)), // 15.625% (5 = (4 + 6) / 2)
];

impl SaveState {
    pub fn new(name: [u8; NAME_LENGTH]) -> Self {
        SaveState {
            name,
            progress: 0,
            // Targets chosen to cover much of the gamma curve with defaults based on the standard
            // sRGB OETF.
            calibrations: [
                Calibration {
                    target: 16,
                    selection: 24,
                },
                Calibration {
                    target: 8,
                    selection: 17,
                },
                Calibration {
                    target: 24,
                    selection: 28,
                },
                Calibration {
                    target: 4,
                    selection: 12,
                },
                Calibration {
                    target: 12,
                    selection: 21,
                },
                Calibration {
                    target: 20,
                    selection: 26,
                },
                Calibration {
                    target: 28,
                    selection: 30,
                },
                Calibration {
                    target: 2,
                    selection: 9,
                },
                Calibration {
                    target: 6,
                    selection: 15,
                },
                Calibration {
                    target: 1,
                    selection: 6,
                },
                Calibration {
                    target: 3,
                    selection: 11,
                },
                Calibration {
                    target: 5,
                    selection: 14,
                },
            ],
        }
    }
}

#[repr(C)]
pub struct Calibration {
    // Linear channel intensity.
    pub target: u8,
    // Display channel intensity.
    pub selection: u8,
}

pub enum AppState {
    MainMenu, // add struct with selections (new, load)

    /// Show the various save slots. With at most 32 bytes per mapping, we could technically
    /// store thousands of profiles. I'm thinking we probably just need original GBA, GBA SP, and
    /// IPS displays. Although there might be more variation than that, this should give a good
    /// starting point.
    LoadMenu,
    NewMenu,           // slot number, name?
    CalibrationScreen, // forward/back/color/channel/checker color 1/checker color 2.
}

impl AppState {

}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
