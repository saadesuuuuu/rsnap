//! Bidirectional mapping between universal Windows Virtual-Key IDs (`KeyId`)
//! and Linux `input-event-codes.h` (`EV_KEY`) codes.

use crate::keys::{KeyId, KEY_NUMPAD_ENTER};

/// Convert a Linux `EV_KEY` code to our universal `KeyId`.
#[allow(dead_code)]
pub fn linux_code_to_key_id(code: u16) -> Option<KeyId> {
    let id: KeyId = match code {
        1 => 0x1B,   // KEY_ESC
        2 => 0x31,   // KEY_1
        3 => 0x32,   // KEY_2
        4 => 0x33,   // KEY_3
        5 => 0x34,   // KEY_4
        6 => 0x35,   // KEY_5
        7 => 0x36,   // KEY_6
        8 => 0x37,   // KEY_7
        9 => 0x38,   // KEY_8
        10 => 0x39,  // KEY_9
        11 => 0x30,  // KEY_0
        12 => 0xBD,  // KEY_MINUS
        13 => 0xBB,  // KEY_EQUAL
        14 => 0x08,  // KEY_BACKSPACE
        15 => 0x09,  // KEY_TAB
        16 => 0x51,  // KEY_Q
        17 => 0x57,  // KEY_W
        18 => 0x45,  // KEY_E
        19 => 0x52,  // KEY_R
        20 => 0x54,  // KEY_T
        21 => 0x59,  // KEY_Y
        22 => 0x55,  // KEY_U
        23 => 0x49,  // KEY_I
        24 => 0x4F,  // KEY_O
        25 => 0x50,  // KEY_P
        26 => 0xDB,  // KEY_LEFTBRACE
        27 => 0xDD,  // KEY_RIGHTBRACE
        28 => 0x0D,  // KEY_ENTER
        29 => 0xA2,  // KEY_LEFTCTRL
        30 => 0x41,  // KEY_A
        31 => 0x53,  // KEY_S
        32 => 0x44,  // KEY_D
        33 => 0x46,  // KEY_F
        34 => 0x47,  // KEY_G
        35 => 0x48,  // KEY_H
        36 => 0x4A,  // KEY_J
        37 => 0x4B,  // KEY_K
        38 => 0x4C,  // KEY_L
        39 => 0xBA,  // KEY_SEMICOLON
        40 => 0xDE,  // KEY_APOSTROPHE
        41 => 0xC0,  // KEY_GRAVE
        42 => 0xA0,  // KEY_LEFTSHIFT
        43 => 0xDC,  // KEY_BACKSLASH
        44 => 0x5A,  // KEY_Z
        45 => 0x58,  // KEY_X
        46 => 0x43,  // KEY_C
        47 => 0x56,  // KEY_V
        48 => 0x42,  // KEY_B
        49 => 0x4E,  // KEY_N
        50 => 0x4D,  // KEY_M
        51 => 0xBC,  // KEY_COMMA
        52 => 0xBE,  // KEY_DOT
        53 => 0xBF,  // KEY_SLASH
        54 => 0xA1,  // KEY_RIGHTSHIFT
        55 => 0x6A,  // KEY_KPASTERISK
        56 => 0xA4,  // KEY_LEFTALT
        57 => 0x20,  // KEY_SPACE
        58 => 0x14,  // KEY_CAPSLOCK
        59 => 0x70,  // KEY_F1
        60 => 0x71,  // KEY_F2
        61 => 0x72,  // KEY_F3
        62 => 0x73,  // KEY_F4
        63 => 0x74,  // KEY_F5
        64 => 0x75,  // KEY_F6
        65 => 0x76,  // KEY_F7
        66 => 0x77,  // KEY_F8
        67 => 0x78,  // KEY_F9
        68 => 0x79,  // KEY_F10
        69 => 0x90,  // KEY_NUMLOCK
        70 => 0x91,  // KEY_SCROLLLOCK
        71 => 0x67,  // KEY_KP7
        72 => 0x68,  // KEY_KP8
        73 => 0x69,  // KEY_KP9
        74 => 0x6D,  // KEY_KPMINUS
        75 => 0x64,  // KEY_KP4
        76 => 0x65,  // KEY_KP5
        77 => 0x66,  // KEY_KP6
        78 => 0x6B,  // KEY_KPPLUS
        79 => 0x61,  // KEY_KP1
        80 => 0x62,  // KEY_KP2
        81 => 0x63,  // KEY_KP3
        82 => 0x60,  // KEY_KP0
        83 => 0x6E,  // KEY_KPDOT
        86 => 0xE2,  // KEY_102ND
        87 => 0x7A,  // KEY_F11
        88 => 0x7B,  // KEY_F12
        96 => KEY_NUMPAD_ENTER, // KEY_KPENTER
        97 => 0xA3,  // KEY_RIGHTCTRL
        98 => 0x6F,  // KEY_KPSLASH
        99 => 0x2C,  // KEY_SYSRQ
        100 => 0xA5, // KEY_RIGHTALT
        102 => 0x24, // KEY_HOME
        103 => 0x26, // KEY_UP
        104 => 0x21, // KEY_PAGEUP
        105 => 0x25, // KEY_LEFT
        106 => 0x27, // KEY_RIGHT
        107 => 0x23, // KEY_END
        108 => 0x28, // KEY_DOWN
        109 => 0x22, // KEY_PAGEDOWN
        110 => 0x2D, // KEY_INSERT
        111 => 0x2E, // KEY_DELETE
        113 => 0xAD, // KEY_MUTE
        114 => 0xAE, // KEY_VOLUMEDOWN
        115 => 0xAF, // KEY_VOLUMEUP
        119 => 0x13, // KEY_PAUSE
        125 => 0x5B, // KEY_LEFTMETA
        126 => 0x5C, // KEY_RIGHTMETA
        127 => 0x5D, // KEY_COMPOSE (Menu)
        128 => 0xA9, // KEY_STOP
        142 => 0x5F, // KEY_SLEEP
        158 => 0xA6, // KEY_BACK
        159 => 0xA7, // KEY_FORWARD
        163 => 0xB0, // KEY_NEXTSONG
        164 => 0xB3, // KEY_PLAYPAUSE
        165 => 0xB1, // KEY_PREVIOUSSONG
        166 => 0xB2, // KEY_STOPCD
        173 => 0xA8, // KEY_REFRESH
        183 => 0x7C, // KEY_F13
        184 => 0x7D, // KEY_F14
        185 => 0x7E, // KEY_F15
        186 => 0x7F, // KEY_F16
        187 => 0x80, // KEY_F17
        188 => 0x81, // KEY_F18
        189 => 0x82, // KEY_F19
        190 => 0x83, // KEY_F20
        191 => 0x84, // KEY_F21
        192 => 0x85, // KEY_F22
        193 => 0x86, // KEY_F23
        194 => 0x87, // KEY_F24
        274 => 0x04, // BTN_MIDDLE
        275 => 0x05, // BTN_SIDE
        276 => 0x06, // BTN_EXTRA
        _ => return None,
    };
    Some(id)
}

/// Convert our universal `KeyId` to a Linux `EV_KEY` code.
#[allow(dead_code)]
pub fn key_id_to_linux_code(id: KeyId) -> Option<u16> {
    let code = match id {
        0x1B => 1,
        0x31 => 2,
        0x32 => 3,
        0x33 => 4,
        0x34 => 5,
        0x35 => 6,
        0x36 => 7,
        0x37 => 8,
        0x38 => 9,
        0x39 => 10,
        0x30 => 11,
        0xBD => 12,
        0xBB => 13,
        0x08 => 14,
        0x09 => 15,
        0x51 => 16,
        0x57 => 17,
        0x45 => 18,
        0x52 => 19,
        0x54 => 20,
        0x59 => 21,
        0x55 => 22,
        0x49 => 23,
        0x4F => 24,
        0x50 => 25,
        0xDB => 26,
        0xDD => 27,
        0x0D => 28,
        0xA2 => 29,
        0x41 => 30,
        0x53 => 31,
        0x44 => 32,
        0x46 => 33,
        0x47 => 34,
        0x48 => 35,
        0x4A => 36,
        0x4B => 37,
        0x4C => 38,
        0xBA => 39,
        0xDE => 40,
        0xC0 => 41,
        0xA0 => 42,
        0xDC => 43,
        0x5A => 44,
        0x58 => 45,
        0x43 => 46,
        0x56 => 47,
        0x42 => 48,
        0x4E => 49,
        0x4D => 50,
        0xBC => 51,
        0xBE => 52,
        0xBF => 53,
        0xA1 => 54,
        0x6A => 55,
        0xA4 => 56,
        0x20 => 57,
        0x14 => 58,
        0x70 => 59,
        0x71 => 60,
        0x72 => 61,
        0x73 => 62,
        0x74 => 63,
        0x75 => 64,
        0x76 => 65,
        0x77 => 66,
        0x78 => 67,
        0x79 => 68,
        0x90 => 69,
        0x91 => 70,
        0x67 => 71,
        0x68 => 72,
        0x69 => 73,
        0x6D => 74,
        0x64 => 75,
        0x65 => 76,
        0x66 => 77,
        0x6B => 78,
        0x61 => 79,
        0x62 => 80,
        0x63 => 81,
        0x60 => 82,
        0x6E => 83,
        0xE2 => 86,
        0x7A => 87,
        0x7B => 88,
        KEY_NUMPAD_ENTER => 96,
        0xA3 => 97,
        0x6F => 98,
        0x2C => 99,
        0xA5 => 100,
        0x24 => 102,
        0x26 => 103,
        0x21 => 104,
        0x25 => 105,
        0x27 => 106,
        0x23 => 107,
        0x28 => 108,
        0x22 => 109,
        0x2D => 110,
        0x2E => 111,
        0xAD => 113,
        0xAE => 114,
        0xAF => 115,
        0x13 => 119,
        0x5B => 125,
        0x5C => 126,
        0x5D => 127,
        0xA9 => 128,
        0x5F => 142,
        0xA6 => 158,
        0xA7 => 159,
        0xB0 => 163,
        0xB3 => 164,
        0xB1 => 165,
        0xB2 => 166,
        0xA8 => 173,
        0x7C => 183,
        0x7D => 184,
        0x7E => 185,
        0x7F => 186,
        0x80 => 187,
        0x81 => 188,
        0x82 => 189,
        0x83 => 190,
        0x84 => 191,
        0x85 => 192,
        0x86 => 193,
        0x87 => 194,
        0x04 => 274,
        0x05 => 275,
        0x06 => 276,
        _ => return None,
    };
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linux_keycode_roundtrip() {
        let samples = [
            0x41, 0x44, 0x57, 0x53, 0x20, 0x0D, KEY_NUMPAD_ENTER, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4,
            0xA5, 0x25, 0x26, 0x27, 0x28, 0x70, 0x7B, 0x7C, 0x87, 0x91, 0xE2, 0x04, 0x05, 0x06,
        ];
        for id in samples {
            let code = key_id_to_linux_code(id).expect("missing linux keycode");
            assert_eq!(linux_code_to_key_id(code), Some(id));
        }
    }
}
