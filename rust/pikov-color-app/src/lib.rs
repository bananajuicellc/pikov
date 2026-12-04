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

/// This is what we end up storing in the save buffer slot.
#[repr(C)]
pub struct SaveState {
    name: String,
    progress: u8,
    calibrations: [Calibration; 10],
}

/// Graph definition to know what selection to use for the next stage.
const SAVE_STATE_PREV: [usize; 9] = [0, 0, 1, 1, 2, 2, 3, 3, 7];

impl SaveState {
    pub fn new(name: String) -> Self {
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
            ],
        }
    }
}

#[repr(C)]
struct Calibration {
    // Linear channel intensity.
    target: u8,
    // Display channel intensity.
    selection: u8,
}

enum AppState {
    MainMenu, // add struct with selections (new, load)
    
    /// Show the various save slots. With at most 32 bytes per mapping, we could technically
    /// store thousands of profiles. I'm thinking we probably just need original GBA, GBA SP, and
    /// IPS displays. Although there might be more variation than that, this should give a good
    /// starting point.
    LoadMenu,
    NewMenu,           // slot number, name?
    CalibrationScreen, // forward/back/color/channel/checker color 1/checker color 2.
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
