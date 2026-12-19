use matrix_display::Rgb8;

pub const LOGO_SIZE: usize = 16;

pub type LogoSprite = [Rgb8; LOGO_SIZE * LOGO_SIZE];

const NAVY: Rgb8 = Rgb8 {
    r: 20,
    g: 40,
    b: 120,
};
const RED: Rgb8 = Rgb8 {
    r: 200,
    g: 16,
    b: 46,
};
const ORANGE: Rgb8 = Rgb8 {
    r: 255,
    g: 102,
    b: 0,
};
const YELLOW: Rgb8 = Rgb8 {
    r: 255,
    g: 204,
    b: 0,
};
const WHITE: Rgb8 = Rgb8::WHITE;

struct AirlineMark {
    iata: &'static str,
    icao: &'static str,
    primary: Rgb8,
    accent: Rgb8,
    stripe: usize,
}

const MARKS: &[AirlineMark] = &[
    AirlineMark {
        iata: "BA",
        icao: "BAW",
        primary: NAVY,
        accent: RED,
        stripe: 2,
    },
    AirlineMark {
        iata: "U2",
        icao: "EZY",
        primary: ORANGE,
        accent: WHITE,
        stripe: 3,
    },
    AirlineMark {
        iata: "FR",
        icao: "RYR",
        primary: NAVY,
        accent: YELLOW,
        stripe: 4,
    },
    AirlineMark {
        iata: "VS",
        icao: "VIR",
        primary: RED,
        accent: WHITE,
        stripe: 5,
    },
    AirlineMark {
        iata: "BY",
        icao: "TOM",
        primary: Rgb8 {
            r: 0,
            g: 90,
            b: 170,
        },
        accent: WHITE,
        stripe: 6,
    },
    AirlineMark {
        iata: "LS",
        icao: "EXS",
        primary: Rgb8 {
            r: 16,
            g: 16,
            b: 16,
        },
        accent: YELLOW,
        stripe: 7,
    },
    AirlineMark {
        iata: "W6",
        icao: "WZZ",
        primary: Rgb8 {
            r: 197,
            g: 16,
            b: 126,
        },
        accent: WHITE,
        stripe: 8,
    },
    AirlineMark {
        iata: "LH",
        icao: "DLH",
        primary: NAVY,
        accent: YELLOW,
        stripe: 9,
    },
    AirlineMark {
        iata: "AF",
        icao: "AFR",
        primary: NAVY,
        accent: RED,
        stripe: 10,
    },
    AirlineMark {
        iata: "KL",
        icao: "KLM",
        primary: Rgb8 {
            r: 0,
            g: 161,
            b: 222,
        },
        accent: WHITE,
        stripe: 2,
    },
    AirlineMark {
        iata: "EK",
        icao: "UAE",
        primary: RED,
        accent: WHITE,
        stripe: 3,
    },
    AirlineMark {
        iata: "QR",
        icao: "QTR",
        primary: Rgb8 {
            r: 92,
            g: 16,
            b: 48,
        },
        accent: WHITE,
        stripe: 4,
    },
    AirlineMark {
        iata: "AA",
        icao: "AAL",
        primary: Rgb8 {
            r: 0,
            g: 80,
            b: 160,
        },
        accent: RED,
        stripe: 5,
    },
    AirlineMark {
        iata: "DL",
        icao: "DAL",
        primary: NAVY,
        accent: RED,
        stripe: 6,
    },
    AirlineMark {
        iata: "UA",
        icao: "UAL",
        primary: NAVY,
        accent: WHITE,
        stripe: 7,
    },
    AirlineMark {
        iata: "LM",
        icao: "LOG",
        primary: Rgb8 {
            r: 0,
            g: 70,
            b: 140,
        },
        accent: WHITE,
        stripe: 8,
    },
];

#[must_use]
pub fn logo_sprite(logo_id: &str) -> Option<LogoSprite> {
    MARKS.iter().find_map(|mark| {
        (logo_id == mark.iata || logo_id == mark.icao).then_some(block_mark(
            mark.primary,
            mark.accent,
            mark.stripe,
        ))
    })
}

fn block_mark(primary: Rgb8, accent: Rgb8, stripe: usize) -> LogoSprite {
    let mut sprite = [Rgb8::BLACK; LOGO_SIZE * LOGO_SIZE];
    for y in 0..LOGO_SIZE {
        for x in 0..LOGO_SIZE {
            let color = if y == stripe || y == stripe.saturating_add(1) {
                accent
            } else {
                primary
            };
            if let Some(pixel) = sprite.get_mut(y * LOGO_SIZE + x) {
                *pixel = color;
            }
        }
    }
    sprite
}
