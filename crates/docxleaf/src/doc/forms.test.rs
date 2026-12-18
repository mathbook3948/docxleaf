use crate::doc::tests::formatted;
use crate::doc::tests::picture_run;
use crate::doc::tests::with_pictures;

fn form_data(bits: u16, default: u16, entries: &[&str]) -> Vec<u8> {
    let text = |out: &mut Vec<u8>, value: &str| {
        let units: Vec<u16> = value.encode_utf16().collect();
        out.extend_from_slice(&u16::try_from(units.len()).unwrap().to_le_bytes());
        out.extend(units.iter().flat_map(|unit| unit.to_le_bytes()));
    };
    let mut data = vec![0u8; 0x44];
    data[4..6].copy_from_slice(&0x44u16.to_le_bytes());
    data.extend_from_slice(&u32::MAX.to_le_bytes());
    data.extend_from_slice(&bits.to_le_bytes());
    data.extend_from_slice(&[0; 4]);
    text(&mut data, "Field");
    data.extend_from_slice(&[0, 0]);
    data.extend_from_slice(&default.to_le_bytes());
    for _ in 0..5 {
        data.extend_from_slice(&[0; 4]);
    }
    data.extend_from_slice(&0xFFFFu16.to_le_bytes());
    data.extend_from_slice(&u16::try_from(entries.len()).unwrap().to_le_bytes());
    data.extend_from_slice(&[0, 0]);
    for entry in entries {
        text(&mut data, entry);
    }
    let length = u32::try_from(data.len()).unwrap();
    data[..4].copy_from_slice(&length.to_le_bytes());
    data
}

fn form_field(name: &str) -> String {
    format!("\u{13} {name} \u{1}\u{15}")
}

#[test]
fn legacy_check_boxes_and_drop_downs_show_their_state() {
    let mut data = form_data(1 | (25 << 2), 1, &[]);
    let unchecked = data.len();
    data.extend(form_data(1, 1, &[]));
    let chosen = data.len();
    data.extend(form_data(2 | (1 << 2), 0, &["riri", "fifi"]));
    let undefined = data.len();
    data.extend(form_data(2 | (25 << 2), 0, &["riri", "fifi"]));
    let fields = [
        (0, "FORMCHECKBOX"),
        (unchecked, "FORMCHECKBOX"),
        (chosen, "FORMDROPDOWN"),
        (undefined, "FORMDROPDOWN"),
    ];
    let text: String = fields
        .iter()
        .map(|(_, name)| form_field(name) + " ")
        .collect();
    let text = text + "\r";
    let mut runs = Vec::new();
    let mut at = 0;
    let sprms: Vec<Vec<u8>> = fields
        .iter()
        .map(|(offset, _)| picture_run(u32::try_from(*offset).unwrap()))
        .collect();
    for (sprms, (_, name)) in sprms.iter().zip(fields) {
        let mark = at + name.len() + 3;
        runs.push((mark, &sprms[..]));
        runs.push((mark + 1, &[][..]));
        at = mark + 3;
    }
    let file = with_pictures(&[formatted(&text, 0, &runs)], &data, None);
    assert_eq!(crate::to_markdown(&file).unwrap(), "☒ ☐ fifi riri\n");
}

#[test]
fn one_long_drop_down_entry_shown_many_times_stays_linear() {
    let entry = "a".repeat(4000);
    let data = form_data(2, 0, &[&entry]);
    let run = picture_run(0);
    for count in [100usize, 400] {
        let field = form_field("FORMDROPDOWN");
        let text = field.repeat(count) + "\r";
        let mut runs: Vec<(usize, &[u8])> = Vec::new();
        for index in 0..count {
            let mark = index * field.chars().count() + "FORMDROPDOWN".len() + 3;
            runs.push((mark, &run));
            runs.push((mark + 1, &[]));
        }
        let file = with_pictures(&[formatted(&text, 0, &runs)], &data, None);
        let markdown = crate::to_markdown(&file).unwrap();
        assert!(
            markdown.len() <= 2 * file.len(),
            "{} {}",
            markdown.len(),
            file.len()
        );
    }
}
