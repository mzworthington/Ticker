use matrix_display::Rgb8;

pub const LOGO_SIZE: usize = 12;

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
const TUI_BLUE: Rgb8 = Rgb8 {
    r: 0,
    g: 90,
    b: 170,
};
const JET2_RED: Rgb8 = Rgb8 {
    r: 227,
    g: 24,
    b: 55,
};
const WIZZ: Rgb8 = Rgb8 {
    r: 197,
    g: 16,
    b: 126,
};
const KLM_BLUE: Rgb8 = Rgb8 {
    r: 0,
    g: 161,
    b: 222,
};
const QATAR: Rgb8 = Rgb8 {
    r: 92,
    g: 16,
    b: 48,
};
const AA_BLUE: Rgb8 = Rgb8 {
    r: 0,
    g: 80,
    b: 160,
};
const LOGANAIR: Rgb8 = Rgb8 {
    r: 0,
    g: 70,
    b: 140,
};
const GOLD: Rgb8 = Rgb8 {
    r: 212,
    g: 175,
    b: 55,
};

struct AirlineMark {
    iata: &'static str,
    icao: &'static str,
    rows: [&'static str; LOGO_SIZE],
}

const MARKS: &[AirlineMark] = &[
    AirlineMark {
        iata: "BA",
        icao: "BAW",
        rows: [
            "NNNNNNNNNNNN",
            "NNNNNNNRRRNN",
            "NNNNNRRRRWWN",
            "NNNNRRRRRWWN",
            "NNNRRRRRWWWN",
            "NNRRRRRWWWWN",
            "NRRRRRWWWWWN",
            "NRRRRWWWWWNN",
            "NNRRRWWWNNNN",
            "NNNRRWWNNNNN",
            "NNNNWWNNNNNN",
            "NNNNNNNNNNNN",
        ],
    },
    AirlineMark {
        iata: "U2",
        icao: "EZY",
        rows: [
            "OOOOOOOOOOOO",
            "OOOOOOOOOOOO",
            "OOOOOWWWWWOO",
            "OOOOWWOOOOOO",
            "OOOOWWOOOOOO",
            "OOOOWWWWWWOO",
            "OOOOWWOOOOOO",
            "OOOOWWOOOOOO",
            "OOOOOWWWWWOO",
            "OOOOOOOOOOOO",
            "OOOOOOOOOOOO",
            "OOOOOOOOOOOO",
        ],
    },
    AirlineMark {
        iata: "FR",
        icao: "RYR",
        rows: [
            "NNNNNNNNNNNN",
            "NNNYNNNNYNNN",
            "NNNYYNNYYNNN",
            "NNNYYYYYYNNN",
            "NNNYNNNNYNNN",
            "NNNYYYYYYNNN",
            "NNNYNNNNYNNN",
            "NNNYYYYYYNNN",
            "NNNYYNNYYNNN",
            "NNNYNNNNYNNN",
            "NNNNNNNNNNNN",
            "NNNNNNNNNNNN",
        ],
    },
    AirlineMark {
        iata: "VS",
        icao: "VIR",
        rows: [
            "RRRRRRRRRRRR",
            "RRRRRRRRRRRR",
            "RRWWRRRRWWRR",
            "RRWWRRRRWWRR",
            "RRRWWRRWWRRR",
            "RRRWWRRWWRRR",
            "RRRRWWWWRRRR",
            "RRRRWWWWRRRR",
            "RRRRRWWRRRRR",
            "RRRRRRRRRRRR",
            "RRRRRRRRRRRR",
            "RRRRRRRRRRRR",
        ],
    },
    AirlineMark {
        iata: "BY",
        icao: "TOM",
        rows: [
            "BBBBBBBBBBBB",
            "BBBBBBBBBBBB",
            "BBBWWBBWWBBB",
            "BBBBBBBBBBBB",
            "BBBRRRRRRBBB",
            "BBRRBBBBRRBB",
            "BBRBBBBBBRBB",
            "BBBBBBBBBBBB",
            "BBBBBBBBBBBB",
            "BBBBBBBBBBBB",
            "BBBBBBBBBBBB",
            "BBBBBBBBBBBB",
        ],
    },
    AirlineMark {
        iata: "LS",
        icao: "EXS",
        rows: [
            "SSSSSSSSSSSS",
            "SSSSSSSSSSSS",
            "SSWWWWWWWWSS",
            "SSWWSSSSWWSS",
            "SSWWSSSSWWSS",
            "SSWWWWWWWWSS",
            "SSWWSSSSSSSS",
            "SSWWSSSSSSSS",
            "SSWWSSSSSSSS",
            "SSWWSSSSSSSS",
            "SSSSSSSSSSSS",
            "SSSSSSSSSSSS",
        ],
    },
    AirlineMark {
        iata: "W6",
        icao: "WZZ",
        rows: [
            "MMMMMMMMMMMM",
            "MMMMMMMMMMMM",
            "MWWMMMMMMWWM",
            "MWWMMMMMMWWM",
            "MMWWMMMMWWMM",
            "MMMWWMMWWMMM",
            "MMMMWWWWMMMM",
            "MMMMMWWMMMMM",
            "MMMMMWWMMMMM",
            "MMMMMMMMMMMM",
            "MMMMMMMMMMMM",
            "MMMMMMMMMMMM",
        ],
    },
    AirlineMark {
        iata: "LH",
        icao: "DLH",
        rows: [
            "NNNNNNNNNNNN",
            "NNNNNNYYNNNN",
            "NNNNNYYYYNNN",
            "NNNNYYYYYYNN",
            "NNNYYYYYYYNN",
            "NNYYYYYYNNNN",
            "NYYYYYYNNNNN",
            "NNYYYYNNNNNN",
            "NNNYYNNNNNNN",
            "NNNNYYNNNNNN",
            "NNNNNYYNNNNN",
            "NNNNNNNNNNNN",
        ],
    },
    AirlineMark {
        iata: "AF",
        icao: "AFR",
        rows: [
            "NNNNNNNNNNNN",
            "NNNNNNNNNNNN",
            "NNWWWWWWWWNN",
            "NNWWWWWWWWNN",
            "NNWWWWWWWWNN",
            "NNRRRRRRRRNN",
            "NNRRRRRRRRNN",
            "NNRRRRRRRRNN",
            "NNWWWWWWWWNN",
            "NNWWWWWWWWNN",
            "NNNNNNNNNNNN",
            "NNNNNNNNNNNN",
        ],
    },
    AirlineMark {
        iata: "KL",
        icao: "KLM",
        rows: [
            "CCCCCCCCCCCC",
            "CCCCCWWCCCCC",
            "CCCWWWWWWCCC",
            "CCWWCWWCWWCC",
            "CCCWWWWWWCCC",
            "CCCCWWWWCCCC",
            "CCCCCCCCCCCC",
            "CCWWWWWWWWCC",
            "CCCCCCCCCCCC",
            "CCCCCCCCCCCC",
            "CCCCCCCCCCCC",
            "CCCCCCCCCCCC",
        ],
    },
    AirlineMark {
        iata: "EK",
        icao: "UAE",
        rows: [
            "RRRRRRRRRRRR",
            "RRRRRRRRRRRR",
            "RRWWWWWWRRRR",
            "RRWWRRWWRRRR",
            "RRWWWWWWRRRR",
            "RRWWRRRRRRRR",
            "RRWWWWWWRRRR",
            "RRRRRRRRRRRR",
            "RRGGGGGGGGRR",
            "RRRRRRRRRRRR",
            "RRRRRRRRRRRR",
            "RRRRRRRRRRRR",
        ],
    },
    AirlineMark {
        iata: "QR",
        icao: "QTR",
        rows: [
            "QQQQQQQQQQQQ",
            "QQQQQWWQQQQQ",
            "QQQQWWWWQQQQ",
            "QQQWWWWWWQQQ",
            "QQQQWWWWQQQQ",
            "QQQQQWWQQQQQ",
            "QQQQWWWWQQQQ",
            "QQQWWQQWWQQQ",
            "QQWWQQQQWWQQ",
            "QQQQQQQQQQQQ",
            "QQQQQQQQQQQQ",
            "QQQQQQQQQQQQ",
        ],
    },
    AirlineMark {
        iata: "AA",
        icao: "AAL",
        rows: [
            "UUUUUUUUUUUU",
            "UUUUUWWUUUUU",
            "UUUUWWWWUUUU",
            "UUUWWWWWWUUU",
            "UUWWWRRWWWUU",
            "UUUWWWWWWUUU",
            "UUUUWWWWUUUU",
            "UUUWWUUWWUUU",
            "UUWWUUUUWWUU",
            "UUUUUUUUUUUU",
            "UUUUUUUUUUUU",
            "UUUUUUUUUUUU",
        ],
    },
    AirlineMark {
        iata: "DL",
        icao: "DAL",
        rows: [
            "NNNNNNNNNNNN",
            "NNNNNRRNNNNN",
            "NNNNRRRRNNNN",
            "NNNRRRRRRNNN",
            "NNRRRRRRRRNN",
            "NRRRRRRRRRRN",
            "NNRRRRRRRRNN",
            "NNNRRRRRRNNN",
            "NNNNRRRRNNNN",
            "NNNNNRRNNNNN",
            "NNNNNNNNNNNN",
            "NNNNNNNNNNNN",
        ],
    },
    AirlineMark {
        iata: "UA",
        icao: "UAL",
        rows: [
            "NNNNNNNNNNNN",
            "NNNNWWWWWNNN",
            "NNNWWWWWWWNN",
            "NNWWNNNNWWNN",
            "NNWWWWWWWWNN",
            "NNWWNNNNWWNN",
            "NNWWWWWWWWNN",
            "NNNWWWWWWWNN",
            "NNNNWWWWWNNN",
            "NNNNNNNNNNNN",
            "NNNNNNNNNNNN",
            "NNNNNNNNNNNN",
        ],
    },
    AirlineMark {
        iata: "LM",
        icao: "LOG",
        rows: [
            "LLLLLLLLLLLL",
            "LLRRLLLLLLLL",
            "LLRRLLLLLLLL",
            "LLRRLLLLLLLL",
            "LLRRRRRRRRLL",
            "LLRRRRRRRRLL",
            "LLLLLLLLLLLL",
            "LLWWWWWWWWLL",
            "LLLLLLLLLLLL",
            "LLLLLLLLLLLL",
            "LLLLLLLLLLLL",
            "LLLLLLLLLLLL",
        ],
    },
];

#[must_use]
pub fn logo_sprite(logo_id: &str) -> Option<LogoSprite> {
    MARKS.iter().find_map(|mark| {
        (logo_id == mark.iata || logo_id == mark.icao).then_some(sprite_from_rows(mark.rows))
    })
}

fn sprite_from_rows(rows: [&str; LOGO_SIZE]) -> LogoSprite {
    let mut sprite = [Rgb8::BLACK; LOGO_SIZE * LOGO_SIZE];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if let Some(pixel) = sprite.get_mut(y * LOGO_SIZE + x) {
                *pixel = color_for(ch);
            }
        }
    }
    sprite
}

const fn color_for(ch: u8) -> Rgb8 {
    match ch {
        b'N' => NAVY,
        b'R' => RED,
        b'O' => ORANGE,
        b'Y' => YELLOW,
        b'W' => WHITE,
        b'B' => TUI_BLUE,
        b'S' => JET2_RED,
        b'M' => WIZZ,
        b'C' => KLM_BLUE,
        b'Q' => QATAR,
        b'U' => AA_BLUE,
        b'L' => LOGANAIR,
        b'G' => GOLD,
        _ => Rgb8::BLACK,
    }
}
