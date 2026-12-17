use super::u16_at;

const CELL: usize = 20;
const FIRST_MERGED: u16 = 0x0001;
const LONG_OPERAND: u8 = 255;
const MERGED: u16 = 0x0002;
const MERGE_CONTINUE: u16 = 1;
const MERGE_FIRST: u16 = 2;
const OLD_CELL: usize = 10;
const OLD_CHANGE_TABS: u8 = 23;
const OLD_CHARACTER_STYLE: u8 = 80;
const OLD_FONT: u8 = 93;
const OLD_PICTURE: u8 = 68;
const PICTURE: u16 = 0x6A03;
const SYMBOL: u16 = 0x6A09;
const TABLE_DEFINITION: u16 = 0xD608;
const OLD_SYMBOL: u8 = 74;
const OLD_TABLE_DEFINITION: u8 = 190;

const SIZES: [u8; 256] = sizes();
const VARIABLE: u8 = 0xFE;
const LONG: u8 = 0xFD;
const TABS: u8 = 0xFC;
const UNKNOWN: u8 = 0xFF;

const FIXED: &[(u8, u8)] = &[
    (2, 2),
    (4, 1),
    (5, 1),
    (6, 1),
    (7, 1),
    (8, 1),
    (9, 1),
    (10, 1),
    (11, 1),
    (13, 1),
    (14, 1),
    (16, 2),
    (17, 2),
    (18, 2),
    (19, 2),
    (20, 4),
    (21, 2),
    (22, 2),
    (24, 1),
    (25, 1),
    (26, 2),
    (27, 2),
    (28, 2),
    (29, 1),
    (30, 2),
    (31, 2),
    (32, 2),
    (33, 2),
    (34, 2),
    (35, 2),
    (36, 2),
    (37, 1),
    (38, 2),
    (39, 2),
    (40, 2),
    (41, 2),
    (42, 2),
    (43, 2),
    (44, 1),
    (45, 2),
    (46, 2),
    (47, 2),
    (48, 2),
    (49, 2),
    (50, 1),
    (51, 1),
    (65, 1),
    (66, 1),
    (67, 1),
    (69, 2),
    (70, 4),
    (71, 1),
    (72, 2),
    (73, 3),
    (75, 1),
    (80, 2),
    (83, 0),
    (85, 1),
    (86, 1),
    (87, 1),
    (88, 1),
    (89, 1),
    (90, 1),
    (91, 1),
    (92, 1),
    (93, 2),
    (94, 1),
    (95, 3),
    (96, 2),
    (97, 2),
    (98, 1),
    (99, 2),
    (100, 1),
    (101, 1),
    (102, 1),
    (104, 1),
    (107, 2),
    (109, 2),
    (110, 2),
    (117, 1),
    (118, 1),
    (119, 1),
    (121, 2),
    (122, 2),
    (123, 2),
    (124, 2),
    (131, 1),
    (132, 1),
    (136, 3),
    (137, 3),
    (138, 1),
    (139, 1),
    (140, 2),
    (141, 2),
    (142, 1),
    (143, 1),
    (144, 2),
    (145, 2),
    (146, 1),
    (147, 1),
    (148, 2),
    (149, 2),
    (150, 1),
    (151, 1),
    (152, 1),
    (153, 1),
    (154, 2),
    (155, 2),
    (156, 2),
    (157, 2),
    (158, 1),
    (159, 1),
    (160, 2),
    (161, 2),
    (162, 1),
    (163, 1),
    (164, 2),
    (165, 2),
    (166, 2),
    (167, 2),
    (168, 2),
    (169, 2),
    (170, 2),
    (171, 2),
    (182, 2),
    (183, 2),
    (184, 2),
    (185, 1),
    (186, 1),
    (187, 12),
    (189, 2),
    (192, 4),
    (193, 5),
    (194, 4),
    (195, 2),
    (196, 4),
    (197, 2),
    (198, 2),
    (199, 5),
    (200, 4),
];
const VARIABLES: &[u8] = &[3, 12, 15, 52, 68, 74, 81, 82, 103, 105, 106, 108, 120, 133];
const LONGS: &[u8] = &[188, 190, 191];

const fn sizes() -> [u8; 256] {
    let mut sizes = [UNKNOWN; 256];
    let mut index = 0;
    while index < FIXED.len() {
        sizes[FIXED[index].0 as usize] = FIXED[index].1;
        index += 1;
    }
    let mut index = 0;
    while index < VARIABLES.len() {
        sizes[VARIABLES[index] as usize] = VARIABLE;
        index += 1;
    }
    let mut index = 0;
    while index < LONGS.len() {
        sizes[LONGS[index] as usize] = LONG;
        index += 1;
    }
    sizes[OLD_CHANGE_TABS as usize] = TABS;
    sizes
}

pub(super) fn old_sprms(grpprl: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let code = *grpprl.get(at)?;
        if code == 0 {
            return None;
        }
        let (start, length) = match SIZES[usize::from(code)] {
            UNKNOWN => return None,
            VARIABLE => (at + 2, usize::from(*grpprl.get(at + 1)?)),
            LONG => (at + 3, usize::from(u16_at(grpprl, at + 1)?).checked_sub(1)?),
            TABS if grpprl.get(at + 1) == Some(&LONG_OPERAND) => {
                let deleted = usize::from(*grpprl.get(at + 2)?);
                let added = usize::from(*grpprl.get(at + 3 + deleted * 4)?);
                (at + 2, 1 + deleted * 4 + 1 + added * 3)
            }
            TABS => (at + 2, usize::from(*grpprl.get(at + 1)?)),
            size => (at + 1, usize::from(size)),
        };
        let operand = grpprl.get(start..start.checked_add(length)?)?;
        at = start + length;
        Some((code, operand))
    })
}

pub(super) fn font_of(grpprl: &[u8]) -> Option<u16> {
    old_sprms(grpprl)
        .filter(|(code, _)| *code == OLD_FONT)
        .filter_map(|(_, operand)| u16_at(operand, 0))
        .last()
}

pub(super) fn character_style_of(grpprl: &[u8]) -> Option<u16> {
    old_sprms(grpprl)
        .filter(|(code, _)| *code == OLD_CHARACTER_STYLE)
        .filter_map(|(_, operand)| u16_at(operand, 0))
        .last()
}

pub(super) fn translate(grpprl: &[u8], cap: usize) -> Vec<u8> {
    translate_with(grpprl, cap, &mut |_| None)
}

pub(super) fn translate_with(
    grpprl: &[u8],
    cap: usize,
    place: &mut impl FnMut(u32) -> Option<u32>,
) -> Vec<u8> {
    let mut out = Vec::new();
    for (code, operand) in old_sprms(grpprl) {
        #[cfg(test)]
        crate::work::Work::Doc.add(1);
        let mut sprm = Vec::new();
        match code {
            OLD_SYMBOL => {
                let (Some(font), Some(code)) = (u16_at(operand, 0), operand.get(2)) else {
                    continue;
                };
                sprm.extend_from_slice(&SYMBOL.to_le_bytes());
                sprm.extend_from_slice(&font.to_le_bytes());
                sprm.extend_from_slice(&u16::from(*code).to_le_bytes());
            }
            OLD_PICTURE => {
                let Some(offset) = super::u32_at(operand, 0).and_then(&mut *place) else {
                    continue;
                };
                sprm.extend_from_slice(&PICTURE.to_le_bytes());
                sprm.extend_from_slice(&offset.to_le_bytes());
            }
            OLD_TABLE_DEFINITION => {
                let Some(definition) = table_definition(operand) else {
                    continue;
                };
                sprm.extend_from_slice(&TABLE_DEFINITION.to_le_bytes());
                sprm.extend_from_slice(
                    &u16::try_from(definition.len() + 1)
                        .unwrap_or(u16::MAX)
                        .to_le_bytes(),
                );
                sprm.extend(definition);
            }
            _ => {
                let Some(new) = new_code(code) else {
                    continue;
                };
                sprm.extend_from_slice(&new.to_le_bytes());
                sprm.extend_from_slice(operand);
            }
        }
        if out.len() + sprm.len() > cap {
            break;
        }
        out.extend(sprm);
    }
    out
}

fn new_code(code: u8) -> Option<u16> {
    Some(match code {
        2 => 0x4600,
        9 => 0x2407,
        17 => 0x840F,
        24 => 0x2416,
        25 => 0x2417,
        65 => 0x0800,
        75 => 0x080A,
        80 => 0x4A30,
        85 => 0x0835,
        86 => 0x0836,
        87 => 0x0837,
        90 => 0x083A,
        91 => 0x083B,
        92 => 0x083C,
        93 => 0x4A4F,
        94 => 0x2A3E,
        104 => 0x2A48,
        117 => 0x0855,
        142 => 0x3009,
        143 => 0x300A,
        _ => return None,
    })
}

fn table_definition(operand: &[u8]) -> Option<Vec<u8>> {
    let columns = usize::from(*operand.first()?);
    let edges = 1 + (columns + 1) * 2;
    let mut out = operand.get(..edges)?.to_vec();
    for column in 0..columns {
        let at = edges + column * OLD_CELL;
        let flags = u16_at(operand, at).unwrap_or(0);
        let merge = if flags & FIRST_MERGED != 0 {
            MERGE_FIRST
        } else if flags & MERGED != 0 {
            MERGE_CONTINUE
        } else {
            0
        };
        let mut cell = [0u8; CELL];
        cell[..2].copy_from_slice(&merge.to_le_bytes());
        out.extend_from_slice(&cell);
    }
    Some(out)
}
