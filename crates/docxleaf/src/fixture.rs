use miniz_oxide::deflate::compress_to_vec;

use crate::error::Error;
use crate::limits::Limits;
use crate::model::Document;
use crate::package::Package;
use crate::xml::Tree;
use crate::xml::TreeBudget;
use crate::xml::parse_within;
use crate::zip::crc32;

pub(crate) const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
pub(crate) const W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
pub(crate) const W15: &str = "http://schemas.microsoft.com/office/word/2012/wordml";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const RELATIONSHIP_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

pub(crate) fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    build(entries, false)
}

pub(crate) fn zip_deflated(entries: &[(&str, &[u8])]) -> Vec<u8> {
    build(entries, true)
}

pub(crate) fn docx(document_body: &str) -> Vec<u8> {
    docx_with(document_body, &[])
}

pub(crate) fn docx_with(document_body: &str, parts: &[(&str, &str)]) -> Vec<u8> {
    docx_with_media(document_body, parts, &[], "")
}

pub(crate) fn docx_with_media(
    document_body: &str,
    parts: &[(&str, &str)],
    media: &[(&str, &[u8])],
    content_types: &str,
) -> Vec<u8> {
    let part = |short: &str| {
        parts
            .iter()
            .find(|(name, _)| *name == short)
            .map(|(_, xml)| *xml)
    };
    let mut files: Vec<(String, String)> = Vec::new();
    let mut relationships = String::new();
    for (short, root, kind) in [
        ("styles", "w:styles", "styles"),
        ("numbering", "w:numbering", "numbering"),
        ("footnotes", "w:footnotes", "footnotes"),
        ("endnotes", "w:endnotes", "endnotes"),
        ("settings", "w:settings", "settings"),
        ("comments", "w:comments", "comments"),
        ("commentsExtended", "w15:commentsEx", "commentsExtended"),
        ("header1", "w:hdr", "header"),
        ("header2", "w:hdr", "header"),
        ("header3", "w:hdr", "header"),
        ("footer1", "w:ftr", "footer"),
        ("footer2", "w:ftr", "footer"),
        ("footer3", "w:ftr", "footer"),
    ] {
        if let Some(inner) = part(short) {
            files.push((
                format!("word/{short}.xml"),
                format!(
                    r#"<{root} xmlns:w="{W}" xmlns:r="{R}" xmlns:w14="{W14}" xmlns:w15="{W15}">{inner}</{root}>"#
                ),
            ));
            relationships.push_str(&format!(
                r#"<Relationship Id="rId-{short}" Type="{RELATIONSHIP_TYPE}/{kind}" Target="{short}.xml"/>"#
            ));
            if let Some(inner) = part(&format!("{short}-rels")) {
                files.push((
                    format!("word/_rels/{short}.xml.rels"),
                    format!(
                        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{inner}</Relationships>"#
                    ),
                ));
            }
        }
    }
    for (name, xml) in parts.iter().filter(|(name, _)| name.starts_with("word/")) {
        files.push(((*name).to_string(), (*xml).to_string()));
    }
    relationships.push_str(part("rels").unwrap_or_default());
    let content_types = format!(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>{content_types}</Types>"#
    );
    let package_rels = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{RELATIONSHIP_TYPE}/officeDocument" Target="word/document.xml"/></Relationships>"#
    );
    let document = format!(
        r#"<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>{document_body}</w:body></w:document>"#
    );
    let document_rels = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{relationships}</Relationships>"#
    );
    let mut entries: Vec<(&str, &[u8])> = vec![
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", package_rels.as_bytes()),
        ("word/document.xml", document.as_bytes()),
        ("word/_rels/document.xml.rels", document_rels.as_bytes()),
    ];
    for (name, xml) in &files {
        entries.push((name, xml.as_bytes()));
    }
    entries.extend_from_slice(media);
    zip_deflated(&entries)
}

fn build(entries: &[(&str, &[u8])], deflate: bool) -> Vec<u8> {
    let mut archive = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let (method, stored) = if deflate {
            (8u16, compress_to_vec(data, 6))
        } else {
            (0u16, data.to_vec())
        };
        let crc = crc32(data);
        let offset = u32::try_from(archive.len()).unwrap();
        let name_length = u16::try_from(name.len()).unwrap();
        let compressed = u32::try_from(stored.len()).unwrap();
        let uncompressed = u32::try_from(data.len()).unwrap();

        archive.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        archive.extend_from_slice(&20u16.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(&method.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(&0x21u16.to_le_bytes());
        archive.extend_from_slice(&crc.to_le_bytes());
        archive.extend_from_slice(&compressed.to_le_bytes());
        archive.extend_from_slice(&uncompressed.to_le_bytes());
        archive.extend_from_slice(&name_length.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(name.as_bytes());
        archive.extend_from_slice(&stored);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x21u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&compressed.to_le_bytes());
        central.extend_from_slice(&uncompressed.to_le_bytes());
        central.extend_from_slice(&name_length.to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let central_offset = u32::try_from(archive.len()).unwrap();
    let central_size = u32::try_from(central.len()).unwrap();
    let count = u16::try_from(entries.len()).unwrap();
    archive.extend_from_slice(&central);
    archive.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    archive.extend_from_slice(&[0; 4]);
    archive.extend_from_slice(&count.to_le_bytes());
    archive.extend_from_slice(&count.to_le_bytes());
    archive.extend_from_slice(&central_size.to_le_bytes());
    archive.extend_from_slice(&central_offset.to_le_bytes());
    archive.extend_from_slice(&0u16.to_le_bytes());
    archive
}

pub(crate) fn parse_xml(bytes: &[u8], limits: &Limits) -> Result<Tree, Error> {
    parse_within(bytes, limits, &mut TreeBudget::new(limits))
}

pub(crate) fn read(bytes: &[u8]) -> Result<Document, Error> {
    let mut package = Package::open(bytes, &Limits::default())?;
    crate::body::read(&mut package)
}

pub(crate) fn compound(name: &str, data: &[u8]) -> Vec<u8> {
    const SECTOR: usize = 512;
    const END: u32 = 0xFFFF_FFFE;
    const FREE: u32 = 0xFFFF_FFFF;
    let mini = data.len() < 4096;
    let mut payload = data.to_vec();
    let unit = if mini { 64 } else { SECTOR };
    payload.resize(payload.len().div_ceil(unit).max(1) * unit, 0);
    let mut file = vec![0u8; SECTOR];
    file[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    let put = |file: &mut Vec<u8>, at: usize, value: u32| {
        file[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    file[0x18..0x1A].copy_from_slice(&0x3Eu16.to_le_bytes());
    file[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    file[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    file[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    file[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
    put(&mut file, 0x2C, 1);
    put(&mut file, 0x30, 1);
    put(&mut file, 0x38, 4096);
    put(&mut file, 0x3C, if mini { 2 } else { END });
    put(&mut file, 0x40, u32::from(mini));
    put(&mut file, 0x44, END);
    for index in 0..109 {
        put(
            &mut file,
            0x4C + index * 4,
            if index == 0 { 0 } else { FREE },
        );
    }
    let data_sectors = payload.len().div_ceil(SECTOR);
    let mut fat = vec![FREE; SECTOR / 4];
    fat[0] = 0xFFFF_FFFD;
    fat[1] = END;
    fat[2] = END;
    for index in 0..data_sectors {
        fat[3 + index] = if index + 1 == data_sectors {
            END
        } else {
            u32::try_from(4 + index).unwrap()
        };
    }
    for value in fat {
        file.extend_from_slice(&value.to_le_bytes());
    }
    let entry = |name: &str, kind: u8, start: u32, size: usize| {
        let mut entry = vec![0u8; 128];
        let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
        for (index, unit) in units.iter().enumerate() {
            entry[index * 2..index * 2 + 2].copy_from_slice(&unit.to_le_bytes());
        }
        entry[0x40..0x42].copy_from_slice(&u16::try_from(units.len() * 2).unwrap().to_le_bytes());
        entry[0x42] = kind;
        entry[0x44..0x50].fill(0xFF);
        entry[0x74..0x78].copy_from_slice(&start.to_le_bytes());
        entry[0x78..0x7C].copy_from_slice(&u32::try_from(size).unwrap().to_le_bytes());
        entry
    };
    let mut directory = entry(
        "Root Entry",
        5,
        if mini { 3 } else { END },
        if mini { payload.len() } else { 0 },
    );
    directory.extend(entry(name, 2, if mini { 0 } else { 3 }, data.len()));
    directory.resize(SECTOR, 0);
    file.extend(directory);
    let mut mini_fat = vec![FREE; SECTOR / 4];
    if mini {
        let count = payload.len() / 64;
        for (index, slot) in mini_fat.iter_mut().enumerate().take(count) {
            *slot = if index + 1 == count {
                END
            } else {
                u32::try_from(index + 1).unwrap()
            };
        }
    }
    for value in mini_fat {
        file.extend_from_slice(&value.to_le_bytes());
    }
    file.extend(payload);
    file.resize(SECTOR * (4 + data_sectors), 0);
    file
}
