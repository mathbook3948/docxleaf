use super::FUNCTIONS;
use super::Joint;
use super::close_option;
use super::command_for;
use super::delimiter;
use super::join;
use super::nary_command;

const END: u8 = 0;
const LINE: u8 = 1;
const CHAR: u8 = 2;
const TMPL: u8 = 3;
const PILE: u8 = 4;
const MATRIX: u8 = 5;
const EMBELL: u8 = 6;
const RULER: u8 = 7;
const FONT_STYLE_DEF: u8 = 8;
const SIZE: u8 = 9;
const COLOR: u8 = 15;
const COLOR_DEF: u8 = 16;
const FONT_DEF: u8 = 17;
const EQN_PREFS: u8 = 18;
const ENCODING_DEF: u8 = 19;
const FUTURE: u8 = 100;

const NUDGE: u8 = 0x08;
const MAC_ROMAN: u32 = 10000;
const WINDOWS_LATIN: u32 = 1252;

#[cfg(test)]
thread_local! {
    static WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

const FACE_TEXT: i16 = 1;
const FACE_FUNCTION: i16 = 2;
const FACE_LOWER_GREEK: i16 = 4;
const FACE_UPPER_GREEK: i16 = 5;
const FACE_SYMBOL: i16 = 6;
const FACE_VECTOR: i16 = 7;
const FACE_EXPAND: i16 = 22;
const FACE_MARKER: i16 = 23;
const FACE_SPACE: i16 = 24;

pub(crate) fn latex(native: &[u8], max_depth: usize) -> Option<String> {
    let (version, nodes, _) = parse(native, max_depth)?;
    write(version, &nodes)
}

pub(crate) fn latex_of_ole1(native: &[u8], max_depth: usize) -> Option<String> {
    let declared = usize::try_from(u32::from_le_bytes(native.get(..4)?.try_into().ok()?)).ok()?;
    let body = native.get(4..)?;
    let body = body.get(..declared.min(body.len()))?;
    let mut parser = Parser::new(body, max_depth)?;
    let nodes = parser.list()?;
    write(parser.version, &nodes)
}

fn write(version: u8, nodes: &[Node]) -> Option<String> {
    let mut writer = Writer::new(version);
    writer.line(nodes);
    if writer.lost {
        return None;
    }
    let mut text = writer.out.trim_start();
    loop {
        let trimmed = text.trim_end();
        text = trimmed.strip_suffix("\\").unwrap_or(trimmed);
        if text.len() == trimmed.len() {
            break;
        }
    }
    (!text.is_empty()).then(|| text.to_string())
}

fn parse(native: &[u8], max_depth: usize) -> Option<(u8, Vec<Node>, usize)> {
    let header = usize::from(u16::from_le_bytes([*native.first()?, *native.get(1)?]));
    let declared = native.get(8..12).and_then(|bytes| {
        usize::try_from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])).ok()
    })?;
    let body = native.get(header..)?;
    let body = body.get(..declared.min(body.len()))?;
    let mut parser = Parser::new(body, max_depth)?;
    let nodes = parser.list()?;
    Some((parser.version, nodes, body.len() - parser.at))
}

#[derive(Debug)]
enum Node {
    Char(Glyph),
    Line(Vec<Node>),
    Template {
        selector: u8,
        variation: u16,
        items: Vec<Node>,
    },
    Pile {
        align: u8,
        lines: Vec<Node>,
    },
    Matrix {
        columns: usize,
        cells: Vec<Node>,
    },
}

#[derive(Debug)]
struct Glyph {
    face: i16,
    code: Option<u32>,
    embellishments: Vec<u8>,
}

struct Parser<'b> {
    bytes: &'b [u8],
    at: usize,
    version: u8,
    depth: usize,
    max_depth: usize,
}

impl<'b> Parser<'b> {
    fn new(bytes: &'b [u8], max_depth: usize) -> Option<Self> {
        let version = *bytes.first()?;
        let mut parser = Self {
            bytes,
            at: 5,
            version,
            depth: 0,
            max_depth,
        };
        match version {
            2 | 3 => {}
            5 => {
                parser.string()?;
                parser.byte()?;
            }
            _ => return None,
        }
        Some(parser)
    }

    fn byte(&mut self) -> Option<u8> {
        #[cfg(test)]
        WORK.with(|work| work.set(work.get() + 1));
        let byte = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(byte)
    }

    fn word(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.byte()?, self.byte()?]))
    }

    fn skip(&mut self, count: usize) -> Option<()> {
        self.at = self.at.checked_add(count)?;
        (self.at <= self.bytes.len()).then_some(())
    }

    fn unsigned(&mut self) -> Option<u16> {
        match self.byte()? {
            255 => self.word(),
            value => Some(u16::from(value)),
        }
    }

    fn string(&mut self) -> Option<()> {
        while self.byte()? != 0 {}
        Some(())
    }

    fn tag(&mut self) -> Option<(u8, u8)> {
        let byte = self.byte()?;
        if self.version <= 3 {
            return Some((byte & 0x0F, byte >> 4));
        }
        let options = match byte {
            LINE | CHAR | TMPL | PILE | MATRIX | EMBELL | COLOR_DEF | EQN_PREFS => self.byte()?,
            _ => 0,
        };
        Some((byte, options))
    }

    fn nudge(&mut self, options: u8) -> Option<()> {
        if options & NUDGE != 0 {
            let dx = self.byte()?;
            let dy = self.byte()?;
            if dx == 128 && dy == 128 {
                self.skip(4)?;
            }
        }
        Some(())
    }

    fn list(&mut self) -> Option<Vec<Node>> {
        self.depth += 1;
        if self.depth > self.max_depth {
            return None;
        }
        let mut nodes = Vec::new();
        loop {
            let (kind, options) = self.tag()?;
            if kind == END {
                break;
            }
            if let Some(node) = self.record(kind, options)? {
                nodes.push(node);
            }
        }
        self.depth -= 1;
        Some(nodes)
    }

    fn record(&mut self, kind: u8, options: u8) -> Option<Option<Node>> {
        if self.version <= 3 && kind > 14 {
            return None;
        }
        let node = match kind {
            LINE => Some(self.line(options)?),
            CHAR => Some(Node::Char(self.glyph(options)?)),
            TMPL => Some(self.template(options)?),
            PILE => Some(self.pile(options)?),
            MATRIX => Some(self.matrix(options)?),
            EMBELL => {
                self.nudge(options)?;
                self.byte()?;
                None
            }
            RULER => {
                self.ruler()?;
                None
            }
            FONT_STYLE_DEF if self.version <= 3 => {
                self.skip(2)?;
                self.string()?;
                None
            }
            FONT_STYLE_DEF => {
                self.unsigned()?;
                self.byte()?;
                None
            }
            SIZE => {
                match self.byte()? {
                    101 => self.skip(2)?,
                    100 => self.skip(3)?,
                    _ => self.skip(1)?,
                }
                None
            }
            10..=14 => None,
            COLOR => {
                self.unsigned()?;
                None
            }
            COLOR_DEF => {
                let values = if options & 0x01 != 0 { 4 } else { 3 };
                self.skip(values * 2)?;
                if options & 0x04 != 0 {
                    self.string()?;
                }
                None
            }
            FONT_DEF => {
                self.unsigned()?;
                self.string()?;
                None
            }
            EQN_PREFS => {
                self.dimensions()?;
                self.dimensions()?;
                let styles = self.byte()?;
                for _ in 0..styles {
                    if self.unsigned()? != 0 {
                        self.byte()?;
                    }
                }
                None
            }
            ENCODING_DEF => {
                self.string()?;
                None
            }
            FUTURE.. => {
                let length = usize::from(self.unsigned()?);
                self.skip(length)?;
                None
            }
            _ => return None,
        };
        Some(node)
    }

    fn dimensions(&mut self) -> Option<()> {
        let mut remaining = self.byte()?;
        let mut byte = 0;
        let mut high = true;
        let mut unit = true;
        while remaining > 0 {
            if high {
                byte = self.byte()?;
            }
            let nibble = if high { byte >> 4 } else { byte & 0x0F };
            high = !high;
            if unit {
                unit = false;
            } else if nibble == 0x0F {
                remaining -= 1;
                unit = true;
            }
        }
        Some(())
    }

    fn ruler(&mut self) -> Option<()> {
        let stops = usize::from(self.byte()?);
        self.skip(stops * 3)
    }

    fn line(&mut self, options: u8) -> Option<Node> {
        self.nudge(options)?;
        if options & 0x04 != 0 {
            self.skip(2)?;
        }
        if options & 0x02 != 0 {
            self.tag()?;
            self.ruler()?;
        }
        if options & 0x01 != 0 {
            return Some(Node::Line(Vec::new()));
        }
        Some(Node::Line(self.list()?))
    }

    fn glyph(&mut self, options: u8) -> Option<Glyph> {
        self.nudge(options)?;
        let face = i16::from(self.byte()?) - 128;
        let mut code = None;
        let embellished;
        if self.version == 2 {
            let byte = self.byte()?;
            code = Some(self.eight_bit(face, byte));
            embellished = options & 0x02 != 0;
        } else if self.version <= 3 {
            code = Some(u32::from(self.word()?));
            embellished = options & 0x02 != 0;
        } else {
            if options & 0x20 == 0 {
                code = Some(u32::from(self.word()?));
            }
            if options & 0x04 != 0 {
                self.skip(1)?;
            }
            if options & 0x10 != 0 {
                self.skip(2)?;
            }
            embellished = options & 0x01 != 0;
        }
        let mut embellishments = Vec::new();
        if embellished {
            loop {
                let (kind, options) = self.tag()?;
                if kind == END {
                    break;
                }
                if kind != EMBELL {
                    return None;
                }
                self.nudge(options)?;
                embellishments.push(self.byte()?);
                if self.version <= 3 && self.byte()? != END {
                    return None;
                }
            }
        }
        Some(Glyph {
            face,
            code,
            embellishments,
        })
    }

    fn eight_bit(&self, face: i16, code: u8) -> u32 {
        if matches!(face, FACE_LOWER_GREEK | FACE_UPPER_GREEK | FACE_SYMBOL) {
            return crate::symbols::to_unicode("Symbol", u32::from(code))
                .map_or(u32::from(code), u32::from);
        }
        let page = if self.bytes.get(1) == Some(&0) {
            MAC_ROMAN
        } else {
            WINDOWS_LATIN
        };
        code.checked_sub(0x80)
            .and_then(|index| crate::pages::table(page)?.get(usize::from(index)).copied())
            .filter(|unit| *unit != 0)
            .map_or(u32::from(code), u32::from)
    }

    fn template(&mut self, options: u8) -> Option<Node> {
        self.nudge(options)?;
        let selector = self.byte()?;
        let first = self.byte()?;
        let variation = if self.version == 5 && first & 0x80 != 0 {
            u16::from(first & 0x7F) | (u16::from(self.byte()?) << 8)
        } else {
            u16::from(first)
        };
        self.skip(1)?;
        let items = self.list()?;
        Some(Node::Template {
            selector,
            variation,
            items,
        })
    }

    fn pile(&mut self, options: u8) -> Option<Node> {
        self.nudge(options)?;
        let align = self.byte()?;
        self.skip(1)?;
        if options & 0x02 != 0 {
            self.tag()?;
            self.ruler()?;
        }
        Some(Node::Pile {
            align,
            lines: self.list()?,
        })
    }

    fn matrix(&mut self, options: u8) -> Option<Node> {
        self.nudge(options)?;
        self.skip(3)?;
        let rows = usize::from(self.byte()?);
        let columns = usize::from(self.byte()?);
        self.skip((rows + 1).div_ceil(4))?;
        self.skip((columns + 1).div_ceil(4))?;
        Some(Node::Matrix {
            columns,
            cells: self.list()?,
        })
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Fence {
        left: bool,
        right: bool,
    },
    Root,
    Fraction {
        slash: bool,
    },
    Under {
        double: bool,
    },
    Over {
        double: bool,
    },
    Arrow {
        left: bool,
        right: bool,
        below: bool,
    },
    BigOperator(&'static str),
    Limit,
    Brace {
        over: bool,
    },
    LongDivision,
    Scripts {
        before: bool,
    },
    Dirac,
    Accent(&'static str),
    Plain,
}

impl Shape {
    fn of(version: u8, selector: u8, variation: u16) -> Self {
        if version <= 3 {
            Self::v3(selector, variation)
        } else {
            Self::v5(selector, variation)
        }
    }

    fn v5(selector: u8, variation: u16) -> Self {
        match selector {
            0..=8 => Self::Fence {
                left: variation & 0x01 != 0,
                right: variation & 0x02 != 0,
            },
            9 => Self::Fence {
                left: true,
                right: true,
            },
            10 => Self::Root,
            11 => Self::Fraction {
                slash: variation & 0x02 != 0,
            },
            12 => Self::Under {
                double: variation & 0x01 != 0,
            },
            13 => Self::Over {
                double: variation & 0x01 != 0,
            },
            14 => Self::Arrow {
                left: variation & 0x10 != 0,
                right: variation & 0x20 != 0 || variation & 0x10 == 0,
                below: variation & 0x0C == 0x08,
            },
            15 => Self::BigOperator(match (variation & 0x03, variation & 0x04 != 0) {
                (2, false) => "iint",
                (3, false) => "iiint",
                (1, true) => "oint",
                (2, true) => "oiint",
                (3, true) => "oiiint",
                _ => "int",
            }),
            16 | 22 => Self::BigOperator("sum"),
            17 => Self::BigOperator("prod"),
            18 => Self::BigOperator("coprod"),
            19 => Self::BigOperator("bigcup"),
            20 => Self::BigOperator("bigcap"),
            21 => Self::BigOperator("int"),
            23 => Self::Limit,
            24 | 25 => Self::Brace {
                over: variation & 0x01 != 0,
            },
            26 => Self::LongDivision,
            27..=29 => Self::Scripts {
                before: variation & 0x01 != 0,
            },
            30 => Self::Dirac,
            31 => Self::Accent(match (variation & 0x04 != 0, variation & 0x03) {
                (false, 1) => "overleftarrow",
                (false, 3) => "overleftrightarrow",
                (true, 1) => "underleftarrow",
                (true, 3) => "underleftrightarrow",
                (true, _) => "underrightarrow",
                _ => "overrightarrow",
            }),
            32 => Self::Accent("widetilde"),
            33 => Self::Accent("widehat"),
            34 => Self::Accent("overgroup"),
            36 => Self::Accent("cancel"),
            37 => Self::Accent("boxed"),
            _ => Self::Plain,
        }
    }

    fn v3(selector: u8, variation: u16) -> Self {
        match selector {
            0..=12 => Self::Fence {
                left: variation != 2,
                right: variation != 1,
            },
            13 => Self::Root,
            14 => Self::Fraction { slash: false },
            15 => Self::Scripts { before: false },
            16 => Self::Under {
                double: variation != 0,
            },
            17 => Self::Over {
                double: variation != 0,
            },
            18..=20 => Self::Arrow {
                left: selector != 19,
                right: selector != 18,
                below: variation == 1,
            },
            21 => Self::BigOperator("int"),
            22 => Self::BigOperator("iint"),
            23 => Self::BigOperator("iiint"),
            24 => Self::BigOperator("oint"),
            25 => Self::BigOperator("oiint"),
            26 => Self::BigOperator("oiiint"),
            27 => Self::Brace { over: true },
            28 => Self::Brace { over: false },
            29 | 30 | 43 => Self::BigOperator("sum"),
            31 | 32 => Self::BigOperator("prod"),
            33 | 34 => Self::BigOperator("coprod"),
            35 | 36 => Self::BigOperator("bigcup"),
            37 | 38 => Self::BigOperator("bigcap"),
            39 => Self::Limit,
            40 => Self::LongDivision,
            41 => Self::Fraction { slash: true },
            42 => Self::BigOperator("int"),
            44 => Self::Scripts { before: true },
            45 => Self::Dirac,
            46 => Self::Accent("underrightarrow"),
            47 => Self::Accent("overrightarrow"),
            48 => Self::Accent("overgroup"),
            _ => Self::Plain,
        }
    }
}

struct Writer {
    out: String,
    version: u8,
    joint: Joint,
    lost: bool,
}

impl Writer {
    fn new(version: u8) -> Self {
        Self {
            out: String::new(),
            version,
            joint: Joint::Text,
            lost: false,
        }
    }

    fn raw(&mut self, text: &str) {
        #[cfg(test)]
        WORK.with(|work| work.set(work.get() + 1));
        join(&mut self.out, &mut self.joint, text);
    }

    fn command(&mut self, name: &str) {
        self.raw("\\");
        self.raw(name);
        self.joint = Joint::Command;
    }

    fn row_break(&mut self) {
        self.raw("\\\\");
        self.joint = Joint::Row;
    }

    fn line(&mut self, nodes: &[Node]) {
        let mut index = 0;
        while let Some(node) = nodes.get(index) {
            if let Node::Char(glyph) = node
                && matches!(glyph.face, FACE_FUNCTION | FACE_TEXT)
                && glyph.embellishments.is_empty()
            {
                let face = glyph.face;
                let mut word = String::new();
                while let Some(Node::Char(glyph)) = nodes.get(index)
                    && glyph.face == face
                    && glyph.embellishments.is_empty()
                    && let Some(character) = glyph.code.and_then(char::from_u32)
                {
                    word.push(character);
                    index += 1;
                }
                if word.is_empty() {
                    self.glyph(glyph);
                    index += 1;
                } else {
                    self.word(&word, face);
                }
                continue;
            }
            self.node(node, index == 0);
            index += 1;
        }
    }

    fn word(&mut self, word: &str, face: i16) {
        if face == FACE_FUNCTION {
            let trimmed = word.trim();
            if FUNCTIONS.contains(&trimmed) {
                self.command(trimmed);
                return;
            }
            if !trimmed.is_empty()
                && trimmed
                    .chars()
                    .all(|character| character.is_ascii_alphabetic())
            {
                self.raw("\\operatorname{");
                self.raw(trimmed);
                self.raw("}");
                return;
            }
            for character in word.chars() {
                self.character(character, face);
            }
            return;
        }
        if word.trim().is_empty() {
            self.raw("\\ ");
            return;
        }
        let mut open = false;
        for character in word.chars() {
            if is_unreadable(character) {
                self.lost = true;
                continue;
            }
            let special = matches!(
                character,
                '{' | '}' | '$' | '%' | '#' | '&' | '_' | '\\' | '^' | '~'
            );
            let textual = character.is_alphanumeric()
                || character.is_whitespace()
                || (character.is_ascii_punctuation() && !special);
            if !textual {
                if open {
                    self.raw("}");
                    open = false;
                }
                if !special {
                    self.character(character, face);
                    continue;
                }
            }
            if special && open {
                self.raw("}");
                open = false;
            } else if !special && !open {
                self.raw("\\text{");
                open = true;
            }
            match character {
                '\\' => self.command("backslash"),
                '^' => self.raw("\\hat{}"),
                '~' => self.command("sim"),
                _ if special => {
                    self.raw("\\");
                    self.out.push(character);
                }
                _ => self.out.push(character),
            }
        }
        if open {
            self.raw("}");
        }
    }

    fn node(&mut self, node: &Node, first: bool) {
        match node {
            Node::Char(glyph) => self.glyph(glyph),
            Node::Line(nodes) => self.line(nodes),
            Node::Template {
                selector,
                variation,
                items,
            } => self.template(*selector, *variation, items, first),
            Node::Pile { align, lines } => {
                if let [line] = lines.as_slice() {
                    self.node(line, first);
                    return;
                }
                self.raw(match align {
                    2 => "\\begin{array}{c}",
                    3 => "\\begin{array}{r}",
                    _ => "\\begin{array}{l}",
                });
                for (index, line) in lines.iter().enumerate() {
                    if index > 0 {
                        self.row_break();
                    }
                    self.node(line, true);
                }
                self.raw("\\end{array}");
            }
            Node::Matrix { columns, cells } => {
                let columns = (*columns).max(1);
                self.raw("\\begin{matrix}");
                for (index, cell) in cells.iter().enumerate() {
                    if index > 0 {
                        if index % columns == 0 {
                            self.row_break();
                        } else {
                            self.raw("&");
                        }
                    }
                    self.node(cell, true);
                }
                self.raw("\\end{matrix}");
            }
        }
    }

    fn glyph(&mut self, glyph: &Glyph) {
        if matches!(glyph.face, FACE_EXPAND | FACE_MARKER) {
            return;
        }
        let Some(character) = glyph.code.and_then(char::from_u32) else {
            self.lost = true;
            return;
        };
        let accents: Vec<&'static str> = glyph
            .embellishments
            .iter()
            .filter_map(|code| accent(*code))
            .collect();
        if glyph.embellishments.contains(&10) {
            self.command("not");
        }
        for accent in accents.iter().rev() {
            self.command(accent);
            self.raw("{");
        }
        if glyph.face == FACE_VECTOR && character.is_alphanumeric() {
            self.raw("\\mathbf{");
            self.character(character, glyph.face);
            self.raw("}");
        } else {
            self.character(character, glyph.face);
        }
        for _ in &accents {
            self.raw("}");
        }
        for code in &glyph.embellishments {
            match code {
                5 => self.prime("'"),
                6 => self.prime("''"),
                18 => self.prime("'''"),
                _ => {}
            }
        }
    }

    fn character(&mut self, character: char, face: i16) {
        let code = u32::from(character);
        if face == FACE_SPACE || (0xEF00..=0xEF0F).contains(&code) {
            match code {
                0xEF00 | 0xEF08 | 0x200B | 0xFEFF => {}
                0xEF01 | 0x2009 | 0x200A | 0x2006 => self.raw("\\,"),
                0xEF02 | 0x2005 => self.raw("\\:"),
                0xEF03 | 0x2004 => self.raw("\\;"),
                0xEF04 | 0x2003 | 0x2001 => self.command("quad"),
                0xEF05 => self.command("qquad"),
                _ => self.raw("\\ "),
            }
            return;
        }
        if is_unreadable(character) {
            self.lost = true;
            return;
        }
        match character {
            ' ' => {}
            '{' => self.raw("\\{"),
            '}' => self.raw("\\}"),
            '\\' => self.command("backslash"),
            '$' | '%' | '#' | '&' | '_' => {
                self.raw("\\");
                self.out.push(character);
            }
            '^' => self.command("wedge"),
            '~' => self.command("sim"),
            '\u{2212}' => self.raw("-"),
            '\'' | '\u{2032}' => self.prime("'"),
            '\u{2033}' => self.prime("''"),
            _ => match command_for(character) {
                Some(command) => self.command(command),
                None => {
                    let mut buffer = [0; 4];
                    self.raw(character.encode_utf8(&mut buffer));
                }
            },
        }
    }

    fn option(&mut self, node: &Node) {
        self.raw("[");
        let opened = self.out.len();
        self.node(node, true);
        close_option(&mut self.out, opened);
        self.joint = Joint::Text;
    }

    fn fence(&mut self, side: &str, character: Option<char>) {
        let shown = character.map(String::from).unwrap_or_default();
        let Some(known) = delimiter(&shown) else {
            if side == "right" {
                self.command("right");
                self.raw(".");
            }
            shown
                .chars()
                .for_each(|shown| self.character(shown, FACE_EXPAND));
            if side == "left" {
                self.command("left");
                self.raw(".");
            }
            return;
        };
        self.command(side);
        match known
            .strip_prefix('\\')
            .filter(|name| name.starts_with(char::is_alphabetic))
        {
            Some(name) => self.command(name),
            None => self.raw(known),
        }
    }

    fn slot(&mut self, node: Option<&Node>) {
        self.raw("{");
        if let Some(node) = node {
            self.node(node, true);
        }
        self.raw("}");
    }

    fn template(&mut self, selector: u8, variation: u16, items: &[Node], first: bool) {
        let slots: Vec<&Node> = items
            .iter()
            .filter(|item| !matches!(item, Node::Char(_)))
            .collect();
        let glyphs: Vec<&Glyph> = items
            .iter()
            .filter_map(|item| match item {
                Node::Char(glyph) => Some(glyph),
                _ => None,
            })
            .collect();
        let slot = |index: usize| slots.get(index).copied().filter(|node| !is_blank(node));
        match Shape::of(self.version, selector, variation) {
            Shape::Fence { left, right } => {
                let fence = |index: usize, shown: bool| {
                    glyphs
                        .get(index)
                        .and_then(|glyph| glyph.code)
                        .and_then(char::from_u32)
                        .filter(|_| shown)
                };
                self.fence("left", fence(0, left));
                self.node_or_nothing(slots.first().copied());
                self.fence("right", fence(1, right));
            }
            Shape::Root => {
                self.command("sqrt");
                if let Some(index) = slot(1) {
                    self.option(index);
                }
                self.slot(slots.first().copied());
            }
            Shape::Fraction { slash: true } => {
                self.slot(slots.first().copied());
                self.raw("/");
                self.slot(slots.get(1).copied());
            }
            Shape::Fraction { slash: false } => {
                self.command("frac");
                self.slot(slots.first().copied());
                self.slot(slots.get(1).copied());
            }
            Shape::Under { double } => self.wrap(
                &["underline"; 2][..if double { 2 } else { 1 }],
                slots.first().copied(),
            ),
            Shape::Over { double } => self.wrap(
                &["overline"; 2][..if double { 2 } else { 1 }],
                slots.first().copied(),
            ),
            Shape::Arrow { left, right, below } => {
                self.command(match (left, right) {
                    (true, true) => "xleftrightarrow",
                    (true, false) => "xleftarrow",
                    _ => "xrightarrow",
                });
                let (top, bottom) = if below {
                    (None, slot(0))
                } else {
                    (slot(0), slot(1))
                };
                if let Some(bottom) = bottom {
                    self.option(bottom);
                }
                self.slot(top);
            }
            Shape::BigOperator(fallback) => {
                let operator = glyphs
                    .last()
                    .and_then(|glyph| glyph.code)
                    .and_then(char::from_u32)
                    .and_then(|character| nary_command(&character.to_string()))
                    .unwrap_or(fallback);
                match operator {
                    "oiint" => self.raw("∯"),
                    "oiiint" => self.raw("∰"),
                    _ => self.command(operator),
                }
                self.limits(slot(1), slot(2));
                self.node_or_nothing(slots.first().copied());
            }
            Shape::Limit => {
                self.node_or_nothing(slots.first().copied());
                self.limits(slot(1), slot(2));
            }
            Shape::Brace { over } => {
                self.command(if over { "overbrace" } else { "underbrace" });
                self.slot(slots.first().copied());
                if let Some(label) = slot(1) {
                    self.raw(if over { "^" } else { "_" });
                    self.slot(Some(label));
                    self.joint = Joint::Script {
                        sub: !over,
                        sup: over,
                    };
                }
            }
            Shape::LongDivision => {
                if let Some(quotient) = slot(1) {
                    self.command("overset");
                    self.slot(Some(quotient));
                    self.raw("{");
                }
                self.command("overline");
                self.raw("{)");
                self.node_or_nothing(slots.first().copied());
                self.raw("}");
                if slot(1).is_some() {
                    self.raw("}");
                }
            }
            Shape::Scripts { before } => {
                if first || before {
                    self.raw("{}");
                }
                self.limits(slot(0), slot(1));
            }
            Shape::Dirac => {
                self.command("langle");
                self.node_or_nothing(slot(0));
                self.raw("|");
                self.node_or_nothing(slot(1));
                self.command("rangle");
            }
            Shape::Accent("overgroup") => {
                self.command("overset");
                self.raw("{\\frown}{");
                self.node_or_nothing(slots.first().copied());
                self.raw("}");
            }
            Shape::Accent(command) => self.wrap(&[command], slots.first().copied()),
            Shape::Plain => {
                for node in slots {
                    self.node(node, true);
                }
            }
        }
    }

    fn wrap(&mut self, commands: &[&str], node: Option<&Node>) {
        for command in commands {
            self.command(command);
            self.raw("{");
        }
        self.node_or_nothing(node);
        for _ in commands {
            self.raw("}");
        }
    }

    fn limits(&mut self, below: Option<&Node>, above: Option<&Node>) {
        if below.is_none() && above.is_none() {
            return;
        }
        let (sub, sup) = match self.joint {
            Joint::Script { sub, sup } => (sub, sup),
            Joint::Prime { sub, .. } => (sub, true),
            _ => (false, false),
        };
        let apart = (below.is_some() && sub) || (above.is_some() && sup);
        if apart {
            self.raw("{}");
        }
        if let Some(below) = below {
            self.raw("_");
            self.slot(Some(below));
        }
        if let Some(above) = above {
            self.raw("^");
            self.slot(Some(above));
        }
        self.joint = Joint::Script {
            sub: below.is_some() || (sub && !apart),
            sup: above.is_some() || (sup && !apart),
        };
    }

    fn prime(&mut self, marks: &str) {
        let joint = self.joint;
        let apart = joint.prime_needs_a_base();
        if apart {
            self.raw("{}");
        }
        self.raw(marks);
        self.joint = joint.after_prime(apart);
    }

    fn node_or_nothing(&mut self, node: Option<&Node>) {
        if let Some(node) = node {
            self.node(node, true);
        }
    }
}

fn is_blank(node: &Node) -> bool {
    match node {
        Node::Line(nodes) => nodes.iter().all(is_blank),
        Node::Char(glyph) => matches!(glyph.face, FACE_EXPAND | FACE_MARKER),
        _ => false,
    }
}

fn is_unreadable(character: char) -> bool {
    character < ' ' || ('\u{E000}'..='\u{F8FF}').contains(&character)
}

fn accent(code: u8) -> Option<&'static str> {
    Some(match code {
        2 => "dot",
        3 => "ddot",
        4 => "dddot",
        8 => "tilde",
        9 => "hat",
        11 | 14 => "overrightarrow",
        12 | 15 => "overleftarrow",
        13 => "overleftrightarrow",
        17 => "bar",
        24 => "ddddot",
        29 => "underline",
        33 | 36 => "underrightarrow",
        34 | 37 => "underleftarrow",
        35 => "underleftrightarrow",
        _ => return None,
    })
}

#[cfg(test)]
#[path = "mtef.test.rs"]
mod tests;
