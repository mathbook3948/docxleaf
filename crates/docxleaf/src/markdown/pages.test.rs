use super::*;
use crate::model::Block;
use crate::model::Inline;
use crate::model::Paragraph;
use crate::model::Role;
use crate::model::TextStyle;

#[test]
fn a_header_part_is_rendered_once_however_many_pages_show_it() {
    let blocks = vec![vec![Block::Paragraph(Paragraph {
        role: Role::Body,
        inlines: vec![Inline::Text {
            text: "Head".to_string(),
            style: TextStyle::default(),
        }],
    })]];
    let mut renderings = 0usize;
    let mut running = Running::new(&blocks, |blocks| {
        renderings += 1;
        render_running(blocks, 0)
    });

    for number in 1..=1000u32 {
        let mut filler = Filler::new(Numbers {
            page: number,
            count: 1000,
            section_pages: 1000,
            format: "decimal",
            chapter: None,
        });
        assert_eq!(
            running.showing(0, usize::MAX, &mut filler).as_deref(),
            Some("Head")
        );
    }

    assert_eq!(renderings, 1);
}
