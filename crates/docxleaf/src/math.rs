use crate::xml::Element;
use crate::xml::Ns;

mod mtef;

pub(crate) use self::mtef::latex as equation;
pub(crate) use self::mtef::latex_of_ole1 as ole1_equation;

const FUNCTIONS: [&str; 32] = [
    "arccos", "arcsin", "arctan", "arg", "cos", "cosh", "cot", "coth", "csc", "deg", "det", "dim",
    "exp", "gcd", "hom", "inf", "ker", "lg", "lim", "liminf", "limsup", "ln", "log", "max", "min",
    "Pr", "sec", "sin", "sinh", "sup", "tan", "tanh",
];

const LIMIT_FUNCTIONS: [&str; 9] = [
    "lim", "liminf", "limsup", "max", "min", "sup", "inf", "gcd", "Pr",
];

pub(crate) fn inline(element: Element<'_>) -> String {
    let mut writer = Writer::default();
    writer.element(element);
    writer.finish()
}

pub(crate) fn display(element: Element<'_>) -> String {
    let mut lines = element
        .elements()
        .filter(|child| child.is(Ns::Math, "oMath"))
        .peekable();
    if lines.peek().is_none() {
        return inline(element);
    }
    let mut writer = Writer::default();
    for line in lines {
        let mark = writer.mark();
        if mark.length > 0 {
            writer.row_break();
        }
        let start = writer.out.len();
        writer.element(line);
        if writer.out[start..].trim().is_empty() {
            writer.rewind(mark);
        }
    }
    writer.finish()
}

#[derive(Clone, Copy, Default)]
enum Joint {
    #[default]
    Text,
    Command,
    Row,
    Script {
        sub: bool,
        sup: bool,
    },
    Prime {
        spaced: bool,
        sub: bool,
    },
}

impl Joint {
    fn prime_needs_a_base(self) -> bool {
        matches!(
            self,
            Self::Script { sup: true, .. } | Self::Prime { spaced: true, .. }
        )
    }

    fn after_prime(self, apart: bool) -> Self {
        let sub = !apart
            && matches!(
                self,
                Self::Script { sub: true, .. } | Self::Prime { sub: true, .. }
            );
        Self::Prime { spaced: false, sub }
    }
}

fn join(out: &mut String, joint: &mut Joint, text: &str) {
    let rest = match *joint {
        Joint::Command if text.starts_with(|first: char| first.is_ascii_alphabetic()) => {
            out.push(' ');
            text
        }
        Joint::Row | Joint::Script { .. } | Joint::Prime { .. } => {
            let body = text.trim_start();
            let space = &text[..text.len() - body.len()];
            out.push_str(space);
            if body.is_empty() {
                if let Joint::Prime { sub, .. } = *joint
                    && !space.is_empty()
                {
                    *joint = Joint::Prime { spaced: true, sub };
                }
                return;
            }
            match (*joint, body.strip_prefix('[')) {
                (Joint::Row, Some(after)) => {
                    out.push_str("{[}");
                    after
                }
                _ => body,
            }
        }
        _ => text,
    };
    *joint = Joint::Text;
    out.push_str(rest);
}

#[derive(Default)]
struct Writer {
    out: String,
    joint: Joint,
    depth: usize,
    align_depth: Option<usize>,
    alignments: usize,
}

#[derive(Clone, Copy)]
struct Mark {
    length: usize,
    joint: Joint,
}

impl Writer {
    fn finish(self) -> String {
        let flat: String = self
            .out
            .chars()
            .map(|character| {
                if character.is_control() {
                    ' '
                } else {
                    character
                }
            })
            .collect();
        flat.trim().to_string()
    }

    fn put(&mut self, text: &str) {
        if !text.is_empty() {
            join(&mut self.out, &mut self.joint, text);
        }
    }

    fn command(&mut self, name: &str) {
        self.put("\\");
        self.out.push_str(name);
        self.joint = Joint::Command;
    }

    fn row_break(&mut self) {
        self.put(" \\\\ ");
        self.joint = Joint::Row;
    }

    fn mark(&self) -> Mark {
        Mark {
            length: self.out.len(),
            joint: self.joint,
        }
    }

    fn rewind(&mut self, mark: Mark) {
        self.out.truncate(mark.length);
        self.joint = mark.joint;
    }

    fn element(&mut self, element: Element<'_>) {
        let structural = element.ns() == Ns::Math
            && !matches!(element.name(), "r" | "t" | "e" | "oMath" | "oMathPara");
        if structural {
            self.depth = self.depth.saturating_add(1);
        }
        self.dispatch(element);
        if structural {
            self.depth = self.depth.saturating_sub(1);
        }
    }

    fn dispatch(&mut self, element: Element<'_>) {
        match (element.ns(), element.name()) {
            (Ns::Math | Ns::W, "r") => self.run(element),
            (Ns::Math, "t") => self.text(&element.text()),
            (Ns::Math, "sSup") => self.script(element, false, true),
            (Ns::Math, "sSub") => self.script(element, true, false),
            (Ns::Math, "sSubSup") => self.script(element, true, true),
            (Ns::Math, "sPre") => self.pre_script(element),
            (Ns::Math, "f") => self.fraction(element),
            (Ns::Math, "rad") => self.radical(element),
            (Ns::Math, "nary") => self.nary(element),
            (Ns::Math, "d") => self.delimiters(element),
            (Ns::Math, "m") => self.matrix(element),
            (Ns::Math, "eqArr") => self.equation_array(element),
            (Ns::Math, "func") => self.function(element),
            (Ns::Math, "acc") => self.accent(element),
            (Ns::Math, "bar") => self.bar(element),
            (Ns::Math, "limLow") => self.limit(element, true),
            (Ns::Math, "limUpp") => self.limit(element, false),
            (Ns::Math, "groupChr") => self.group(element),
            (Ns::Math, name) if name.ends_with("Pr") => {}
            (Ns::W, "del" | "moveFrom" | "rPr" | "pPr") => {}
            _ => self.children(element),
        }
    }

    fn children(&mut self, element: Element<'_>) {
        for child in element.elements() {
            self.element(child);
        }
    }

    fn group_of(&mut self, parent: Element<'_>, name: &str) {
        self.put("{");
        if let Some(child) = parent.child(Ns::Math, name) {
            self.children(child);
        }
        self.put("}");
    }

    fn base(&mut self, parent: Element<'_>) {
        match parent.child(Ns::Math, "e") {
            Some(base) if is_single_atom(base) => {
                let start = self.out.len();
                self.children(base);
                let atom = &self.out[start..];
                if atom.trim().is_empty() || atom.ends_with('\'') {
                    self.out.insert(start, '{');
                    self.put("}");
                }
            }
            _ => self.group_of(parent, "e"),
        }
    }

    fn optional(&mut self, prefix: &str, parent: Element<'_>, name: &str) {
        let mark = self.mark();
        self.put(prefix);
        self.put("{");
        let opened = self.out.len();
        if let Some(child) = parent.child(Ns::Math, name) {
            self.children(child);
        }
        if self.out.len() == opened {
            self.rewind(mark);
        } else {
            self.put("}");
        }
    }

    fn run(&mut self, run: Element<'_>) {
        let properties = run.child(Ns::Math, "rPr");
        let flag = |name: &str| {
            properties
                .and_then(|properties| properties.child(Ns::Math, name))
                .map(|element| (element, element.attribute(Ns::Math, "val")))
        };
        let normal = flag("nor").is_some_and(|(element, _)| is_on(element));
        let plain = flag("sty").is_some_and(|(_, value)| value == Some("p"));
        let mut text = String::new();
        for child in run.elements() {
            if child.is(Ns::Math, "t") || child.is(Ns::W, "t") {
                text.push_str(&child.text());
            }
        }
        if normal || plain {
            let word = text.trim();
            if FUNCTIONS.contains(&word) {
                self.command(word);
                return;
            }
            if is_word(word) {
                self.word(&text);
                return;
            }
        }
        self.text(&text);
    }

    fn text(&mut self, text: &str) {
        for character in text.chars() {
            if character == '&' && self.align_depth == Some(self.depth) {
                self.alignments = self.alignments.saturating_add(1);
                self.put("&");
            } else {
                self.character(character);
            }
        }
    }

    fn character(&mut self, character: char) {
        if let Some(command) = command_for(character) {
            self.command(command);
            return;
        }
        let mut buffer = [0u8; 4];
        match character {
            '&' | '#' | '$' | '%' | '_' | '{' | '}' => {
                self.put("\\");
                self.out.push(character);
            }
            '~' => self.command("sim"),
            '\'' => {
                self.prime("'");
            }
            '^' => self.put("\\hat{}"),
            '\u{2212}' => self.put("-"),
            '\u{b0}' => self.put("{{}^{\\circ}}"),
            '\\' => self.command("backslash"),
            '\u{2061}'..='\u{2064}' => {}
            other if other.is_whitespace() => self.put(" "),
            other => self.put(other.encode_utf8(&mut buffer)),
        }
    }

    fn prime(&mut self, marks: &str) {
        let joint = self.joint;
        let apart = joint.prime_needs_a_base();
        if apart {
            self.put("{}");
        }
        self.put(marks);
        self.joint = joint.after_prime(apart);
    }

    fn word(&mut self, word: &str) {
        self.put("\\text{");
        self.put(&word.replace(char::is_whitespace, " "));
        self.put("}");
    }

    fn script(&mut self, element: Element<'_>, subscript: bool, superscript: bool) {
        self.base(element);
        if subscript {
            self.put("_");
            self.group_of(element, "sub");
        }
        if superscript {
            self.put("^");
            self.group_of(element, "sup");
        }
        self.joint = Joint::Script {
            sub: subscript,
            sup: superscript,
        };
    }

    fn pre_script(&mut self, element: Element<'_>) {
        self.put("{}_");
        self.group_of(element, "sub");
        self.put("^");
        self.group_of(element, "sup");
        self.group_of(element, "e");
    }

    fn fraction(&mut self, element: Element<'_>) {
        let kind = property(element, "fPr", "type");
        match kind.as_deref() {
            Some("lin") => {
                self.group_of(element, "num");
                self.put("/");
                self.group_of(element, "den");
            }
            Some("noBar") => {
                self.command("genfrac");
                self.put("{}{}{0pt}{}");
                self.group_of(element, "num");
                self.group_of(element, "den");
            }
            _ => {
                self.command("frac");
                self.group_of(element, "num");
                self.group_of(element, "den");
            }
        }
    }

    fn radical(&mut self, element: Element<'_>) {
        self.command("sqrt");
        let hidden = element
            .child(Ns::Math, "radPr")
            .and_then(|properties| properties.child(Ns::Math, "degHide"))
            .is_some_and(is_on);
        if !hidden {
            let mark = self.mark();
            self.put("[");
            let opened = self.out.len();
            if let Some(degree) = element.child(Ns::Math, "deg") {
                self.children(degree);
            }
            if self.out.len() == opened {
                self.rewind(mark);
            } else {
                close_option(&mut self.out, opened);
                self.joint = Joint::Text;
            }
        }
        self.group_of(element, "e");
    }

    fn nary(&mut self, element: Element<'_>) {
        let properties = element.child(Ns::Math, "naryPr");
        let hidden = |name: &str| {
            properties
                .and_then(|properties| properties.child(Ns::Math, name))
                .is_some_and(is_on)
        };
        let character = properties
            .and_then(|properties| properties.child(Ns::Math, "chr"))
            .and_then(|chr| chr.attribute(Ns::Math, "val"))
            .unwrap_or("∫");
        match nary_command(character) {
            Some(command) => self.command(command),
            None if character.is_empty() => self.put("{}"),
            None => self.text(character),
        }
        if !hidden("subHide") {
            self.optional("_", element, "sub");
        }
        if !hidden("supHide") {
            self.optional("^", element, "sup");
        }
        self.group_of(element, "e");
    }

    fn delimiters(&mut self, element: Element<'_>) {
        let character = |name: &str, default: &'static str| match element
            .child(Ns::Math, "dPr")
            .and_then(|properties| properties.child(Ns::Math, name))
        {
            Some(chr) => chr.attribute(Ns::Math, "val").unwrap_or(default),
            None => default,
        };
        let open = character("begChr", "(");
        let close = character("endChr", ")");
        let separator = character("sepChr", "|");
        self.fence("left", open);
        let mut first = true;
        for item in element.elements().filter(|child| child.is(Ns::Math, "e")) {
            if !first && !separator.is_empty() {
                self.fence("middle", separator);
            }
            first = false;
            self.children(item);
        }
        self.fence("right", close);
    }

    fn fence(&mut self, side: &str, character: &str) {
        let Some(known) = delimiter(character) else {
            if side == "right" {
                self.command("right");
                self.put(".");
            }
            character.chars().for_each(|shown| self.character(shown));
            if side == "left" {
                self.command("left");
                self.put(".");
            }
            return;
        };
        self.command(side);
        match known
            .strip_prefix('\\')
            .filter(|name| name.starts_with(char::is_alphabetic))
        {
            Some(name) => self.command(name),
            None => self.put(known),
        }
    }

    fn matrix(&mut self, element: Element<'_>) {
        let align_depth = self.align_depth.take();
        self.put("\\begin{matrix} ");
        let mut first_row = true;
        for row in element.elements().filter(|child| child.is(Ns::Math, "mr")) {
            if !first_row {
                self.row_break();
            }
            first_row = false;
            let mut first_cell = true;
            for cell in row.elements().filter(|child| child.is(Ns::Math, "e")) {
                if !first_cell {
                    self.put(" & ");
                }
                first_cell = false;
                self.children(cell);
            }
        }
        self.put(" \\end{matrix}");
        self.align_depth = align_depth;
    }

    fn equation_array(&mut self, element: Element<'_>) {
        let align_depth = self.align_depth.replace(self.depth);
        self.put("\\begin{aligned} ");
        self.joint = Joint::Row;
        let mut first = true;
        for row in element.elements().filter(|child| child.is(Ns::Math, "e")) {
            if !first {
                self.row_break();
            }
            first = false;
            let before = self.alignments;
            let start = self.out.len();
            self.children(row);
            if self.alignments == before {
                self.out.insert(start, '&');
            }
        }
        self.put(" \\end{aligned}");
        self.align_depth = align_depth;
    }

    fn function(&mut self, element: Element<'_>) {
        if let Some(name) = element.child(Ns::Math, "fName") {
            match plain_text(name) {
                Some(text) if FUNCTIONS.contains(&text.as_str()) => self.command(&text),
                Some(text) if !text.is_empty() => {
                    self.put("\\operatorname{");
                    text.chars().for_each(|character| self.character(character));
                    self.put("}");
                }
                Some(_) => {}
                None => self.children(name),
            }
        }
        self.group_of(element, "e");
    }

    fn accent(&mut self, element: Element<'_>) {
        let character = property(element, "accPr", "chr").unwrap_or_else(|| "\u{302}".to_string());
        match accent_command(&character) {
            Some(command) => {
                self.command(command);
                self.group_of(element, "e");
            }
            None => {
                self.command("overset");
                self.put("{");
                self.text(&character);
                self.put("}");
                self.group_of(element, "e");
            }
        }
    }

    fn bar(&mut self, element: Element<'_>) {
        let command = match property(element, "barPr", "pos").as_deref() {
            Some("top") => "overline",
            _ => "underline",
        };
        self.command(command);
        self.group_of(element, "e");
    }

    fn limit(&mut self, element: Element<'_>, below: bool) {
        let function = element
            .child(Ns::Math, "e")
            .and_then(plain_text)
            .filter(|text| below && LIMIT_FUNCTIONS.contains(&text.as_str()));
        if let Some(function) = function {
            self.command(&function);
            self.put("_");
            self.group_of(element, "lim");
            return;
        }
        self.command(if below { "underset" } else { "overset" });
        self.group_of(element, "lim");
        self.group_of(element, "e");
    }

    fn group(&mut self, element: Element<'_>) {
        let top = property(element, "groupChrPr", "pos").as_deref() == Some("top");
        let character = property(element, "groupChrPr", "chr")
            .unwrap_or_else(|| if top { "⏞" } else { "⏟" }.to_string());
        match character.as_str() {
            "⏟" => {
                self.command("underbrace");
                self.group_of(element, "e");
            }
            "⏞" => {
                self.command("overbrace");
                self.group_of(element, "e");
            }
            other => {
                self.command(if top { "overset" } else { "underset" });
                self.put("{");
                self.text(other);
                self.put("}");
                self.group_of(element, "e");
            }
        }
    }
}

fn property(element: Element<'_>, properties: &str, name: &str) -> Option<String> {
    element
        .child(Ns::Math, properties)
        .and_then(|properties| properties.child(Ns::Math, name))
        .and_then(|property| property.attribute(Ns::Math, "val"))
        .map(str::to_string)
}

fn is_on(element: Element<'_>) -> bool {
    !matches!(
        element.attribute(Ns::Math, "val").map(str::trim),
        Some("0" | "false" | "off")
    )
}

fn is_word(text: &str) -> bool {
    text.chars().filter(|c| c.is_alphabetic()).count() >= 2
        && text
            .chars()
            .all(|character| character.is_alphabetic() || character.is_whitespace())
}

fn math_elements(element: Element<'_>) -> impl Iterator<Item = Element<'_>> {
    element
        .elements()
        .filter(|child| !(child.ns() == Ns::Math && child.name().ends_with("Pr")))
}

fn is_single_atom(element: Element<'_>) -> bool {
    let mut content = math_elements(element);
    let (Some(only), None) = (content.next(), content.next()) else {
        return false;
    };
    if only.is(Ns::Math, "d") {
        return true;
    }
    if !only.is(Ns::Math, "r") {
        return false;
    }
    let mut text = String::new();
    for child in only.elements() {
        if child.is(Ns::Math, "t") || child.is(Ns::W, "t") {
            text.push_str(&child.text());
        }
    }
    let plain = only
        .child(Ns::Math, "rPr")
        .is_some_and(|properties| properties.child(Ns::Math, "nor").is_some());
    !plain && text.trim().chars().count() == 1
}

fn plain_text(element: Element<'_>) -> Option<String> {
    let mut text = String::new();
    for child in math_elements(element) {
        if !child.is(Ns::Math, "r") {
            return None;
        }
        for part in child.elements() {
            if part.is(Ns::Math, "t") || part.is(Ns::W, "t") {
                text.push_str(&part.text());
            }
        }
    }
    Some(text.trim().to_string())
}

fn nary_command(character: &str) -> Option<&'static str> {
    Some(match character {
        "∑" => "sum",
        "∏" => "prod",
        "∐" => "coprod",
        "∫" => "int",
        "∬" => "iint",
        "∭" => "iiint",
        "∮" => "oint",
        "⋃" | "∪" => "bigcup",
        "⋂" | "∩" => "bigcap",
        "⋁" | "∨" => "bigvee",
        "⋀" | "∧" => "bigwedge",
        "⨁" => "bigoplus",
        "⨂" => "bigotimes",
        "⨄" => "biguplus",
        _ => return None,
    })
}

fn accent_command(character: &str) -> Option<&'static str> {
    Some(match character {
        "\u{302}" | "^" | "ˆ" => "hat",
        "\u{303}" | "~" | "˜" => "tilde",
        "\u{304}" | "\u{305}" | "¯" | "‾" => "bar",
        "\u{307}" | "˙" => "dot",
        "\u{308}" | "¨" => "ddot",
        "\u{20DB}" => "dddot",
        "\u{20D7}" | "→" => "vec",
        "\u{30C}" | "ˇ" => "check",
        "\u{306}" | "˘" => "breve",
        "\u{301}" | "´" => "acute",
        "\u{300}" | "`" => "grave",
        _ => return None,
    })
}

fn delimiter(character: &str) -> Option<&'static str> {
    Some(match character.trim() {
        "" => ".",
        "(" => "(",
        ")" => ")",
        "[" => "[",
        "]" => "]",
        "|" => "|",
        "/" => "/",
        "<" => "<",
        ">" => ">",
        "{" => "\\{",
        "}" => "\\}",
        "\\" => "\\backslash",
        "‖" | "∥" => "\\Vert",
        "⟨" | "\u{2329}" | "\u{3008}" => "\\langle",
        "⟩" | "\u{232a}" | "\u{3009}" => "\\rangle",
        "⌊" => "\\lfloor",
        "⌋" => "\\rfloor",
        "⌈" => "\\lceil",
        "⌉" => "\\rceil",
        "⟮" => "\\lgroup",
        "⟯" => "\\rgroup",
        "⎰" => "\\lmoustache",
        "⎱" => "\\rmoustache",
        "↑" => "\\uparrow",
        "↓" => "\\downarrow",
        "↕" => "\\updownarrow",
        "⇑" => "\\Uparrow",
        "⇓" => "\\Downarrow",
        "⇕" => "\\Updownarrow",
        _ => return None,
    })
}

fn close_option(out: &mut String, opened: usize) {
    if out[opened..].contains(['{', ']']) {
        out.insert(opened, '{');
        out.push('}');
    }
    out.push(']');
}

fn command_for(character: char) -> Option<&'static str> {
    Some(match character {
        'α' => "alpha",
        'β' => "beta",
        'γ' => "gamma",
        'δ' => "delta",
        'ε' => "epsilon",
        'ϵ' => "varepsilon",
        'ζ' => "zeta",
        'η' => "eta",
        'θ' => "theta",
        'ϑ' => "vartheta",
        'ι' => "iota",
        'κ' => "kappa",
        'λ' => "lambda",
        'μ' | 'µ' => "mu",
        'ν' => "nu",
        'ξ' => "xi",
        'π' => "pi",
        'ϖ' => "varpi",
        'ρ' => "rho",
        'ϱ' => "varrho",
        'σ' => "sigma",
        'ς' => "varsigma",
        'τ' => "tau",
        'υ' => "upsilon",
        'φ' => "phi",
        'ϕ' => "varphi",
        'χ' => "chi",
        'ψ' => "psi",
        'ω' => "omega",
        'Γ' => "Gamma",
        'Δ' => "Delta",
        'Θ' => "Theta",
        'Λ' => "Lambda",
        'Ξ' => "Xi",
        'Π' => "Pi",
        'Σ' => "Sigma",
        'Υ' => "Upsilon",
        'Φ' => "Phi",
        'Ψ' => "Psi",
        'Ω' => "Omega",
        '±' => "pm",
        '∓' => "mp",
        '×' => "times",
        '÷' => "div",
        '\u{b7}' | '⋅' => "cdot",
        '∘' => "circ",
        '≤' => "leq",
        '≥' => "geq",
        '≠' => "neq",
        '≈' => "approx",
        '≡' => "equiv",
        '≅' => "cong",
        '∼' => "sim",
        '≃' => "simeq",
        '∝' => "propto",
        '≪' => "ll",
        '≫' => "gg",
        '∞' => "infty",
        '∂' => "partial",
        '∇' => "nabla",
        '→' => "rightarrow",
        '←' => "leftarrow",
        '↔' => "leftrightarrow",
        '↦' => "mapsto",
        '↑' => "uparrow",
        '↓' => "downarrow",
        '⇒' => "Rightarrow",
        '⇐' => "Leftarrow",
        '⇔' => "Leftrightarrow",
        '∈' => "in",
        '∉' => "notin",
        '∋' => "ni",
        '⊂' => "subset",
        '⊆' => "subseteq",
        '⊃' => "supset",
        '⊇' => "supseteq",
        '∪' => "cup",
        '∩' => "cap",
        '∖' => "setminus",
        '∅' => "emptyset",
        '∀' => "forall",
        '∃' => "exists",
        '¬' => "neg",
        '∧' => "wedge",
        '∨' => "vee",
        '⊕' => "oplus",
        '⊗' => "otimes",
        '⊥' => "perp",
        '∥' => "parallel",
        '∠' => "angle",
        '∴' => "therefore",
        '∵' => "because",
        '∑' => "sum",
        '∏' => "prod",
        '∫' => "int",
        '√' => "surd",
        '…' => "ldots",
        '⋯' => "cdots",
        '⋮' => "vdots",
        '⋱' => "ddots",
        '′' => "prime",
        'ℏ' => "hbar",
        'ℓ' => "ell",
        'ℝ' => "mathbb{R}",
        'ℕ' => "mathbb{N}",
        'ℤ' => "mathbb{Z}",
        'ℚ' => "mathbb{Q}",
        'ℂ' => "mathbb{C}",
        _ => return None,
    })
}

#[cfg(test)]
#[path = "math.test.rs"]
mod tests;
