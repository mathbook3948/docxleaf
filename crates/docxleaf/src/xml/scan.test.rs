use crate::error::ErrorKind;
use crate::limits::Limits;

use super::super::Mode;
use super::super::Tree;
use super::super::TreeBudget;
use super::super::evented;
use super::super::grown;
use super::super::scanned;

const MODES: [Mode; 3] = [Mode::Whole, Mode::Prefix, Mode::Main];

fn shape(tree: &Tree) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?} {}",
        tree.nodes, tree.attributes, tree.text, tree.name_text, tree.name_spans, tree.root
    )
}

fn outcome(tree: Result<Tree, crate::error::Error>, budget: &TreeBudget) -> String {
    match tree {
        Ok(tree) => format!("{} left {}", shape(&tree), budget.remaining()),
        Err(error) => format!("{:?} {error}", error.kind()),
    }
}

fn scans(text: &str, limits: &Limits, mode: Mode) -> bool {
    let mut budget = TreeBudget::new(limits);
    let Some(parsing) = scanned(text, limits, &mut budget, mode) else {
        return false;
    };
    let fast = outcome(grown(parsing, Ok(()), &mut budget, mode), &budget);
    let mut budget = TreeBudget::new(limits);
    let (parsing, read) = evented(text, limits, &mut budget, mode);
    let slow = outcome(grown(parsing, read, &mut budget, mode), &budget);
    assert_eq!(fast, slow, "{mode:?} {text:?}");
    true
}

fn scans_in_every_mode(text: &str) -> bool {
    let limits = Limits::default();
    let scanned = MODES.map(|mode| scans(text, &limits, mode));
    assert!(
        scanned.iter().all(|one| *one == scanned[0]),
        "{scanned:?} {text:?}"
    );
    scanned[0]
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

fn documents() -> Vec<String> {
    vec![
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<w:document xmlns:w=\"{W}\"><w:body><w:p w:rsidR=\"00A1\"><!-- a > b -- c ---><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t xml:space=\"preserve\">a &amp; b &#x41;&#66; c\r\nd\re </w:t></w:r></w:p><w:sectPr><w:pgSz w:w='12240' w:h=\"15840\" /></w:sectPr></w:body></w:document >\n"
        ),
        format!(
            "<w:r xmlns:w=\"{W}\" xmlns:mc=\"{MC}\" xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\"><mc:AlternateContent><mc:Choice Requires=\"w14\"><w:t>new</w:t></mc:Choice><mc:Fallback><w:t>old</w:t></mc:Fallback></mc:AlternateContent><w:t a=\"1\tb\nc &lt;&#9;&quot;>\" b='x\"y'>z</w:t></w:r>"
        ),
        format!(
            "<w:document xmlns:w=\"{W}\" xmlns:mc=\"{MC}\" xmlns:x=\"urn:x\" mc:Ignorable=\"x\"><x:body><w:p><x:q xmlns:x=\"{W}\" x:val=\"1\"/><w:ins><w:r><w:t>t</w:t></w:r></w:ins></w:p></x:body></w:document>"
        ),
        "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"t\" Target=\"a.xml?x=1&amp;y=2\"/></Relationships>".to_string(),
        "<a>\u{1}x\u{7f}é한<b c=\"\u{2}é\"/>]]></a>".to_string(),
    ]
}

#[test]
fn reads_well_formed_parts_into_the_tree_the_event_reader_grows() {
    for text in documents() {
        assert!(scans_in_every_mode(&text), "{text:?}");
    }
    for text in [
        "",
        "text",
        " <a/> ",
        "<?xml?><a/>",
        "<a>b<!---->c</a><!-- d -->",
    ] {
        assert!(scans_in_every_mode(text), "{text:?}");
    }
}

#[test]
fn leaves_rare_or_broken_markup_to_the_event_reader() {
    for text in [
        "<a><!--></a>",
        "<a><!---></a>",
        "<a><!-- c --</a>",
        "<a><![CDATA[x]]></a>",
        "<a><?pi x?></a>",
        "<!DOCTYPE a><a/>",
        "<a b=\"1\" b=\"2\"/>",
        "<a b=1/>",
        "<a b/>",
        "<a b =\"1\"/>",
        "<a b= \"1\"/>",
        "<a b=\"1\"c=\"2\"/>",
        "<a b=\"<\"/>",
        "<a b=\"1/>",
        "<a><b></a>",
        "<a></a >x</b>",
        "</a>",
        "<a>",
        "<a",
        "<a>&nope;</a>",
        "<a>& b</a>",
        "<a>&amp</a>",
        "<a>&#xD800;</a>",
        "<a b=\"&nope;\"/>",
        "< a/>",
        "<a/ >",
        "<a\"b/>",
        "<a=b/>",
        "<?xml version=\"1.0\"",
        "<a/><b/>",
        "<a xmlns:xml=\"urn:other\"/>",
    ] {
        assert!(!scans_in_every_mode(text), "{text:?}");
    }
}

#[test]
fn agrees_with_the_event_reader_at_every_limit_it_can_reach() {
    let text = &documents()[0];
    for max_tree_bytes in (0..2_000).step_by(7) {
        for max_depth in [1, 3, 5, 6, 512] {
            let limits = Limits {
                max_tree_bytes,
                max_depth,
                ..Limits::default()
            };
            for mode in MODES {
                scans(text, &limits, mode);
            }
        }
    }
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % bound
    }
}

#[test]
fn agrees_with_the_event_reader_on_every_damaged_part_it_still_reads() {
    let pieces: Vec<&str> = "<|>|/|</|/>|=|\"|'|&|;| |\t|\r|\n|\r\n|:|!|?|-|<!--|-->|<![CDATA[|]]>|<?|?>|&amp;|&#10;|&#x|#|xmlns|xmlns:w|w:|mc:|a|x|é|\u{0}|<w:t>|</w:t>|<a b=\"c\">"
        .split('|')
        .collect();
    let limits = Limits::default();
    let mut dice = Dice(20_261_222);
    let mut read = 0;
    for text in documents() {
        for _ in 0..6_000 {
            let mut damaged = text.clone();
            for _ in 0..=dice.below(3) {
                let mut at = dice.below(damaged.len() + 1);
                while !damaged.is_char_boundary(at) {
                    at -= 1;
                }
                let piece = pieces[dice.below(pieces.len())];
                match dice.below(3) {
                    0 => damaged.insert_str(at, piece),
                    1 => {
                        let mut end = (at + 1 + dice.below(4)).min(damaged.len());
                        while !damaged.is_char_boundary(end) {
                            end += 1;
                        }
                        damaged.replace_range(at..end, piece);
                    }
                    _ => damaged.truncate(at),
                }
            }
            let mode = MODES[dice.below(MODES.len())];
            read += usize::from(scans(&damaged, &limits, mode));
        }
    }

    assert!(read > 3_000, "{read}");
}

#[test]
fn a_part_the_scanner_gives_up_on_costs_the_budget_only_once() {
    let limits = Limits::default();
    let mut budget = TreeBudget::new(&limits);
    let text = "<a><b c=\"d\">text</b><?pi?></a>";

    super::super::parse_within(text.as_bytes(), &limits, &mut budget).unwrap();
    let spent = limits.max_tree_bytes - budget.remaining();

    let mut alone = TreeBudget::new(&limits);
    let (parsing, read) = evented(text, &limits, &mut alone, Mode::Whole);
    grown(parsing, read, &mut alone, Mode::Whole).unwrap();
    assert_eq!(spent, limits.max_tree_bytes - alone.remaining());
    assert_eq!(
        super::super::parse_within(b"<a><b></a>", &limits, &mut budget)
            .unwrap_err()
            .kind(),
        ErrorKind::BadXml
    );
}
