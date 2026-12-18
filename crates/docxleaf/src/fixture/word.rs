use super::compound::compound_streams;

pub(crate) struct WordStyle<'s> {
    pub(crate) built_in: u16,
    pub(crate) name: &'s str,
    pub(crate) base: u16,
    pub(crate) sprms: &'s [u8],
    pub(crate) character: &'s [u8],
}

pub(crate) struct WordParagraph<'s> {
    pub(crate) text: &'s str,
    pub(crate) style: u16,
    pub(crate) sprms: &'s [u8],
    pub(crate) runs: &'s [(usize, &'s [u8])],
}

pub(crate) struct WordLevel<'s> {
    pub(crate) format: u8,
    pub(crate) start: u32,
    pub(crate) text: &'s str,
    pub(crate) indent: i16,
}

pub(crate) struct WordList<'s> {
    pub(crate) id: u32,
    pub(crate) levels: &'s [WordLevel<'s>],
    pub(crate) starts: &'s [(u8, u32)],
}

pub(crate) fn word_97(
    paragraphs: &[WordParagraph<'_>],
    styles: &[WordStyle<'_>],
    sections: &[(u32, &[u8])],
) -> Vec<u8> {
    word_97_with_lists(paragraphs, styles, sections, &[])
}

pub(crate) fn word_97_with_lists(
    paragraphs: &[WordParagraph<'_>],
    styles: &[WordStyle<'_>],
    sections: &[(u32, &[u8])],
    lists: &[WordList<'_>],
) -> Vec<u8> {
    let (mut word, mut table) = word_streams(paragraphs, styles, sections);
    let mut definitions = i16::try_from(lists.len()).unwrap().to_le_bytes().to_vec();
    for list in lists {
        definitions.extend_from_slice(&list.id.to_le_bytes());
        definitions.extend_from_slice(&[0; 4]);
        for _ in 0..9 {
            definitions.extend_from_slice(&0x0FFFu16.to_le_bytes());
        }
        definitions.push(u8::from(list.levels.len() == 1));
        definitions.push(0);
    }
    let headers = definitions.len();
    for list in lists {
        let count = if list.levels.len() == 1 { 1 } else { 9 };
        for index in 0..count {
            let fallback = WordLevel {
                format: 0,
                start: 1,
                text: "",
                indent: 0,
            };
            let level = list.levels.get(index).unwrap_or(&fallback);
            let mut fixed = [0u8; 28];
            fixed[..4].copy_from_slice(&level.start.to_le_bytes());
            fixed[4] = level.format;
            fixed[25] = 4;
            definitions.extend_from_slice(&fixed);
            definitions.extend_from_slice(&[0x0F, 0x84]);
            definitions.extend_from_slice(&level.indent.to_le_bytes());
            let units: Vec<u16> = level.text.encode_utf16().collect();
            definitions.extend_from_slice(&u16::try_from(units.len()).unwrap().to_le_bytes());
            for unit in units {
                definitions.extend_from_slice(&unit.to_le_bytes());
            }
        }
    }
    let mut instances = u32::try_from(lists.len()).unwrap().to_le_bytes().to_vec();
    for list in lists {
        instances.extend_from_slice(&list.id.to_le_bytes());
        instances.extend_from_slice(&[0; 8]);
        instances.push(u8::try_from(list.starts.len()).unwrap());
        instances.extend_from_slice(&[0; 3]);
    }
    for list in lists {
        instances.extend_from_slice(&u32::MAX.to_le_bytes());
        for (level, start) in list.starts {
            instances.extend_from_slice(&start.to_le_bytes());
            instances.extend_from_slice(&(u32::from(*level) | 0x10).to_le_bytes());
        }
    }
    let blob = 154;
    let mut point = |slot: usize, data: Vec<u8>, length: usize| {
        let at = u32::try_from(table.len()).unwrap();
        word[blob + slot * 4..blob + slot * 4 + 4].copy_from_slice(&at.to_le_bytes());
        word[blob + slot * 4 + 4..blob + slot * 4 + 8]
            .copy_from_slice(&u32::try_from(length).unwrap().to_le_bytes());
        table.extend(data);
    };
    if !lists.is_empty() {
        point(146, definitions, headers);
        let length = instances.len();
        point(148, instances, length);
    }
    word_file(&word, &table)
}

pub(crate) fn word_file(word: &[u8], table: &[u8]) -> Vec<u8> {
    compound_streams(&[("WordDocument", word), ("1Table", table)])
}

pub(crate) fn word_streams(
    paragraphs: &[WordParagraph<'_>],
    styles: &[WordStyle<'_>],
    sections: &[(u32, &[u8])],
) -> (Vec<u8>, Vec<u8>) {
    const TEXT_AT: usize = 1024;
    const PAGE: usize = 512;
    let index = |value: usize| u32::try_from(value).unwrap();
    let mut word = vec![0u8; TEXT_AT];
    let mut table = Vec::new();
    let put16 = |bytes: &mut Vec<u8>, at: usize, value: u16| {
        bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
    };
    let put32 = |bytes: &mut Vec<u8>, at: usize, value: u32| {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    put16(&mut word, 0, 0xA5EC);
    put16(&mut word, 2, 0x00C1);
    put16(&mut word, 0x0A, 0x0200);
    put16(&mut word, 32, 14);
    put16(&mut word, 62, 22);
    put16(&mut word, 152, 93);
    let blob = 154;
    let mut runs = Vec::new();
    let mut looks = Vec::new();
    let mut characters = 0usize;
    for paragraph in paragraphs {
        let start = word.len();
        for unit in paragraph.text.encode_utf16() {
            word.extend_from_slice(&unit.to_le_bytes());
            characters += 1;
        }
        let mut papx = paragraph.style.to_le_bytes().to_vec();
        papx.extend_from_slice(paragraph.sprms);
        runs.push((index(start), index(word.len()), papx));
        let mut edges = vec![(0, &[][..])];
        edges.extend_from_slice(paragraph.runs);
        for (at, (from, sprms)) in edges.iter().enumerate() {
            let to = edges
                .get(at + 1)
                .map_or((word.len() - start) / 2, |next| next.0);
            if from < &to {
                looks.push((
                    index(start + from * 2),
                    index(start + to * 2),
                    sprms.to_vec(),
                ));
            }
        }
    }
    put32(&mut word, 64 + 3 * 4, index(characters));
    let mut pages = Vec::new();
    let mut remaining = runs.as_slice();
    while !remaining.is_empty() {
        word.resize(word.len().next_multiple_of(PAGE), 0);
        let page = word.len() / PAGE;
        let mut fkp = vec![0u8; PAGE];
        let mut count = 0;
        let mut used = 0;
        while count < remaining.len() {
            let papx = &remaining[count].2;
            let size = papx_size(papx);
            if 4 * (count + 2) + 13 * (count + 1) + used + size + 1 > PAGE {
                break;
            }
            used += size;
            count += 1;
        }
        assert!(count > 0, "a paragraph's properties do not fit one page");
        let mut offset = PAGE - 1;
        for (slot, (start, end, papx)) in remaining[..count].iter().enumerate() {
            put32(&mut fkp, slot * 4, *start);
            put32(&mut fkp, (slot + 1) * 4, *end);
            let cb = papx.len() / 2 + 1;
            offset = (offset - papx_size(papx)) & !1;
            fkp[offset] = u8::try_from(cb).unwrap();
            fkp[offset + 1..offset + 1 + papx.len()].copy_from_slice(papx);
            fkp[(count + 1) * 4 + slot * 13] = u8::try_from(offset / 2).unwrap();
        }
        fkp[PAGE - 1] = u8::try_from(count).unwrap();
        pages.push((remaining[0].0, remaining[count - 1].1, page));
        word.extend(fkp);
        remaining = &remaining[count..];
    }
    let mut character_pages = Vec::new();
    let mut remaining = looks.as_slice();
    while !remaining.is_empty() {
        word.resize(word.len().next_multiple_of(PAGE), 0);
        let page = word.len() / PAGE;
        let mut fkp = vec![0u8; PAGE];
        let mut count = 0;
        let mut used = 0;
        while count < remaining.len() {
            let size = (remaining[count].2.len() + 2) & !1;
            if 5 * (count + 1) + 4 + used + size + 1 > PAGE {
                break;
            }
            used += size;
            count += 1;
        }
        assert!(count > 0, "a run's properties do not fit one page");
        let mut offset = PAGE - 1;
        for (slot, (start, end, chpx)) in remaining[..count].iter().enumerate() {
            put32(&mut fkp, slot * 4, *start);
            put32(&mut fkp, (slot + 1) * 4, *end);
            if chpx.is_empty() {
                continue;
            }
            offset = (offset - chpx.len() - 1) & !1;
            fkp[offset] = u8::try_from(chpx.len()).unwrap();
            fkp[offset + 1..offset + 1 + chpx.len()].copy_from_slice(chpx);
            fkp[(count + 1) * 4 + slot] = u8::try_from(offset / 2).unwrap();
        }
        fkp[PAGE - 1] = u8::try_from(count).unwrap();
        character_pages.push((remaining[0].0, remaining[count - 1].1, page));
        word.extend(fkp);
        remaining = &remaining[count..];
    }
    let mut sepx_at = Vec::new();
    for (_, sprms) in sections {
        sepx_at.push(index(word.len()));
        word.extend_from_slice(&u16::try_from(sprms.len()).unwrap().to_le_bytes());
        word.extend_from_slice(sprms);
    }
    let pointer = |word: &mut Vec<u8>, slot: usize, table: &mut Vec<u8>, data: Vec<u8>| {
        put32(word, blob + slot * 4, index(table.len()));
        put32(word, blob + slot * 4 + 4, index(data.len()));
        table.extend(data);
    };
    let mut clx = vec![2u8];
    clx.extend_from_slice(&16u32.to_le_bytes());
    clx.extend_from_slice(&0u32.to_le_bytes());
    clx.extend_from_slice(&index(characters).to_le_bytes());
    clx.extend_from_slice(&[0, 0]);
    clx.extend_from_slice(&index(TEXT_AT).to_le_bytes());
    clx.extend_from_slice(&[0, 0]);
    pointer(&mut word, 66, &mut table, clx);
    pointer(&mut word, 26, &mut table, bin_table(&pages));
    if !looks.is_empty() {
        pointer(&mut word, 24, &mut table, bin_table(&character_pages));
    }
    let mut sheet = vec![0u8; 20];
    put16(&mut sheet, 0, 18);
    put16(&mut sheet, 2, u16::try_from(styles.len()).unwrap());
    put16(&mut sheet, 4, 10);
    for style in styles {
        let mut std = vec![0u8; 10];
        put16(&mut std, 0, style.built_in);
        put16(&mut std, 2, 1 | (style.base << 4));
        put16(&mut std, 4, 2);
        let units: Vec<u16> = style.name.encode_utf16().collect();
        std.extend_from_slice(&u16::try_from(units.len()).unwrap().to_le_bytes());
        for unit in units {
            std.extend_from_slice(&unit.to_le_bytes());
        }
        std.extend_from_slice(&[0, 0]);
        let mut upx = 0u16.to_le_bytes().to_vec();
        upx.extend_from_slice(style.sprms);
        std.extend_from_slice(&u16::try_from(upx.len()).unwrap().to_le_bytes());
        std.extend(upx);
        std.resize(std.len().next_multiple_of(2), 0);
        std.extend_from_slice(&u16::try_from(style.character.len()).unwrap().to_le_bytes());
        std.extend_from_slice(style.character);
        std.resize(std.len().next_multiple_of(2), 0);
        sheet.extend_from_slice(&u16::try_from(std.len()).unwrap().to_le_bytes());
        sheet.extend(std);
    }
    pointer(&mut word, 2, &mut table, sheet);
    if !sections.is_empty() {
        let mut plc = 0u32.to_le_bytes().to_vec();
        for (end, _) in sections {
            plc.extend_from_slice(&end.to_le_bytes());
        }
        for sepx in &sepx_at {
            plc.extend_from_slice(&[0, 0]);
            plc.extend_from_slice(&sepx.to_le_bytes());
            plc.extend_from_slice(&[0; 6]);
        }
        pointer(&mut word, 12, &mut table, plc);
    }
    (word, table)
}

fn bin_table(pages: &[(u32, u32, usize)]) -> Vec<u8> {
    let mut bins = Vec::new();
    for (start, _, _) in pages {
        bins.extend_from_slice(&start.to_le_bytes());
    }
    if let Some((_, end, _)) = pages.last() {
        bins.extend_from_slice(&end.to_le_bytes());
    }
    for (_, _, page) in pages {
        bins.extend_from_slice(&u32::try_from(*page).unwrap().to_le_bytes());
    }
    bins
}

fn papx_size(papx: &[u8]) -> usize {
    2 * (papx.len() / 2 + 1) + 2
}

pub(crate) struct Word6<'s> {
    pub(crate) paragraphs: &'s [Word6Paragraph<'s>],
    pub(crate) styles: &'s [WordStyle<'s>],
    pub(crate) fonts: &'s [(&'s str, u8)],
    pub(crate) sections: &'s [(u32, &'s [u8])],
    pub(crate) header: &'s [u8],
    pub(crate) boxes: &'s [&'s [u8]],
    pub(crate) language: u16,
    pub(crate) macintosh: bool,
    pub(crate) wide: bool,
}

pub(crate) struct Word6Paragraph<'s> {
    pub(crate) text: &'s [u8],
    pub(crate) style: u16,
    pub(crate) sprms: &'s [u8],
    pub(crate) runs: &'s [(usize, &'s [u8])],
}

pub(crate) fn word_6(file: &Word6<'_>) -> Vec<u8> {
    compound_streams(&[("WordDocument", &word_6_stream(file))])
}

pub(crate) fn word_6_stream(file: &Word6<'_>) -> Vec<u8> {
    const TEXT_AT: usize = 0x300;
    const PAGE: usize = 512;
    let index = |value: usize| u32::try_from(value).unwrap();
    let put16 = |bytes: &mut Vec<u8>, at: usize, value: u16| {
        bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
    };
    let put32 = |bytes: &mut Vec<u8>, at: usize, value: u32| {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    let width = if file.wide { 2 } else { 1 };
    let mut word = vec![0u8; TEXT_AT];
    put16(&mut word, 0, 0xA5DC);
    put16(&mut word, 2, 101);
    put16(&mut word, 6, file.language);
    put16(&mut word, 0x0A, if file.wide { 0x1000 } else { 0 });
    word[0x12] = u8::from(file.macintosh);
    let mut paragraphs = Vec::new();
    let mut looks = Vec::new();
    for paragraph in file.paragraphs {
        let start = word.len();
        word.extend_from_slice(paragraph.text);
        let mut papx = paragraph.style.to_le_bytes().to_vec();
        papx.extend_from_slice(paragraph.sprms);
        papx.resize(papx.len().next_multiple_of(2), 0);
        paragraphs.push((index(start), index(word.len()), papx));
        let mut edges = vec![(0, &[][..])];
        edges.extend_from_slice(paragraph.runs);
        for (at, (from, sprms)) in edges.iter().enumerate() {
            let to = edges
                .get(at + 1)
                .map_or((word.len() - start) / width, |next| next.0);
            if from < &to {
                looks.push((
                    index(start + from * width),
                    index(start + to * width),
                    sprms.to_vec(),
                ));
            }
        }
    }
    let main = word.len();
    let mut headers = Vec::new();
    word.extend_from_slice(file.header);
    if !file.header.is_empty() {
        let length = index(file.header.len() / width);
        for cp in [0, length, length + 1] {
            headers.extend_from_slice(&cp.to_le_bytes());
        }
    }
    let mut boxes = 0u32.to_le_bytes().to_vec();
    let boxes_at = word.len();
    for text in file.boxes {
        word.extend_from_slice(text);
        boxes.extend_from_slice(&index((word.len() - boxes_at) / width).to_le_bytes());
    }
    let box_length = word.len() - boxes_at;
    boxes.extend_from_slice(&index(box_length / width + 1).to_le_bytes());
    if word.len() > main {
        word.push(b'\r');
        paragraphs.push((index(main), index(word.len()), vec![0, 0]));
    }
    let end = word.len();
    put32(&mut word, 0x18, index(TEXT_AT));
    put32(&mut word, 0x1C, index(end));
    put32(&mut word, 0x34, index((main - TEXT_AT) / width));
    put32(&mut word, 0x3C, index(file.header.len() / width));
    put32(&mut word, 0x4C, index(box_length / width));
    if !file.boxes.is_empty() {
        let at = index(word.len());
        put32(&mut word, 0x192 + 18 * 8, at);
        put32(&mut word, 0x192 + 18 * 8 + 4, index(boxes.len()));
        word.extend(boxes);
    }
    let pack = |word: &mut Vec<u8>, runs: &[(u32, u32, Vec<u8>)], paragraphs: bool| {
        let entry = if paragraphs { 7 } else { 1 };
        let mut bins: Vec<(u32, u32, usize)> = Vec::new();
        let mut remaining = runs;
        while !remaining.is_empty() {
            word.resize(word.len().next_multiple_of(PAGE), 0);
            let page = word.len() / PAGE;
            let mut fkp = vec![0u8; PAGE];
            let mut count = 0;
            let mut used = 0;
            while count < remaining.len() {
                let size = (remaining[count].2.len() + 2) & !1;
                if 4 * (count + 2) + entry * (count + 1) + used + size + 1 > PAGE {
                    break;
                }
                used += size;
                count += 1;
            }
            assert!(count > 0, "a run's properties do not fit one page");
            let mut offset = PAGE - 1;
            for (slot, (start, end, bytes)) in remaining[..count].iter().enumerate() {
                put32(&mut fkp, slot * 4, *start);
                put32(&mut fkp, (slot + 1) * 4, *end);
                if bytes.is_empty() {
                    continue;
                }
                offset = (offset - bytes.len() - 1) & !1;
                fkp[offset] = u8::try_from(if paragraphs {
                    bytes.len() / 2
                } else {
                    bytes.len()
                })
                .unwrap();
                fkp[offset + 1..offset + 1 + bytes.len()].copy_from_slice(bytes);
                fkp[(count + 1) * 4 + slot * entry] = u8::try_from(offset / 2).unwrap();
            }
            fkp[PAGE - 1] = u8::try_from(count).unwrap();
            bins.push((remaining[0].0, remaining[count - 1].1, page));
            word.extend(fkp);
            remaining = &remaining[count..];
        }
        let mut plc = Vec::new();
        for (start, _, _) in &bins {
            plc.extend_from_slice(&start.to_le_bytes());
        }
        if let Some((_, end, _)) = bins.last() {
            plc.extend_from_slice(&end.to_le_bytes());
        }
        for (_, _, page) in &bins {
            plc.extend_from_slice(&u16::try_from(*page).unwrap().to_le_bytes());
        }
        plc
    };
    let paragraph_bins = pack(&mut word, &paragraphs, true);
    let character_bins = pack(&mut word, &looks, false);
    let mut sheet = vec![0u8; 16];
    put16(&mut sheet, 0, 14);
    put16(&mut sheet, 2, u16::try_from(file.styles.len()).unwrap());
    put16(&mut sheet, 4, 8);
    for style in file.styles {
        let mut std = vec![0u8; 8];
        put16(&mut std, 0, style.built_in);
        put16(&mut std, 2, 1 | (style.base << 4));
        put16(&mut std, 4, 2);
        std.push(u8::try_from(style.name.len()).unwrap());
        std.extend_from_slice(style.name.as_bytes());
        std.push(0);
        std.resize(std.len().next_multiple_of(2), 0);
        let mut upx = 0u16.to_le_bytes().to_vec();
        upx.extend_from_slice(style.sprms);
        std.extend_from_slice(&u16::try_from(upx.len()).unwrap().to_le_bytes());
        std.extend(upx);
        std.resize(std.len().next_multiple_of(2), 0);
        std.extend_from_slice(&u16::try_from(style.character.len()).unwrap().to_le_bytes());
        std.extend_from_slice(style.character);
        sheet.extend_from_slice(&u16::try_from(std.len()).unwrap().to_le_bytes());
        sheet.extend(std);
    }
    let mut fonts = vec![0u8, 0];
    for (name, charset) in file.fonts {
        let mut entry = vec![0, 0, 0, *charset, 0];
        entry.extend_from_slice(name.as_bytes());
        entry.push(0);
        fonts.push(u8::try_from(entry.len()).unwrap());
        fonts.extend(entry);
    }
    let total = u16::try_from(fonts.len()).unwrap();
    put16(&mut fonts, 0, total);
    let mut sepx_at = Vec::new();
    for (_, sprms) in file.sections {
        word.resize(word.len().next_multiple_of(2), 0);
        sepx_at.push(index(word.len()));
        word.extend_from_slice(&u16::try_from(sprms.len()).unwrap().to_le_bytes());
        word.extend_from_slice(sprms);
    }
    let mut sections = Vec::new();
    if !file.sections.is_empty() {
        sections.extend_from_slice(&0u32.to_le_bytes());
        for (end, _) in file.sections {
            sections.extend_from_slice(&end.to_le_bytes());
        }
        for sepx in &sepx_at {
            sections.extend_from_slice(&[0, 0]);
            sections.extend_from_slice(&sepx.to_le_bytes());
            sections.extend_from_slice(&[0; 6]);
        }
    }
    for (pair, data) in [
        (1, sheet),
        (6, sections),
        (12, character_bins),
        (13, paragraph_bins),
        (15, fonts),
        (11, headers),
    ] {
        let at = index(word.len());
        put32(&mut word, 0x58 + pair * 8, at);
        put32(&mut word, 0x58 + pair * 8 + 4, index(data.len()));
        word.extend(data);
    }
    word
}
