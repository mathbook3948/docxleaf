use super::Sections;
use crate::doc::tests::body;
use crate::doc::tests::styled;
use crate::doc::tests::styles;
use crate::doc::tests::work;
use crate::fixture::cases;
use crate::fixture::word::word_97;

#[test]
fn many_sections_sharing_their_properties_stay_linear() {
    let count = |sections: usize| -> usize {
        let mut word = vec![0u8; sections * 3 + 2];
        word[..2].copy_from_slice(&u16::try_from(sections * 3).unwrap().to_le_bytes());
        for sprm in word[2..].as_chunks_mut::<3>().0 {
            sprm.copy_from_slice(&[0x09, 0x30, 0x02]);
        }
        let mut plc = Vec::new();
        for index in 0..=sections {
            plc.extend_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
        }
        plc.extend(std::iter::repeat_n(0u8, sections * 12));
        let before = work();
        let read = Sections::read(&word, &plc, (0, u32::try_from(plc.len()).unwrap()));
        assert_eq!(read.model(&[]).len(), sections);
        work() - before
    };
    let small = count(1000);
    let large = count(4000);
    assert!(large <= 5 * small, "{small} {large}");
}

cases! {
    page_and_section_breaks_start_pages:
        crate::to_markdown(&word_97(
            &[
                body("One\r"),
                body("Two\u{c}Three\r"),
                styled("Four\r", 3, &[]),
                body("Five\u{c}"),
                body("Six\r"),
            ],
            &styles(),
            &[(24, &[]), (28, &[0x09, 0x30, 2])],
        )).unwrap()
        => "<!-- page 1 -->\n\nOne\n\nTwo\n\n<!-- page 2 -->\n\nThree\n\n<!-- page 3 -->\n\nFour\n\nFive\n\n<!-- page 4 -->\n\nSix\n";
}
