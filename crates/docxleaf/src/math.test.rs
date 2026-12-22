use super::*;
use crate::fixture::cases;
use crate::fixture::parse_xml as parse;
use crate::limits::Limits;

const OPEN: &str =
    r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">"#;

fn runs(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some(start) = rest.find('‹') {
        let before = rest.get(..start).unwrap_or_default();
        out.push_str(before);
        let after = rest.get(start + '‹'.len_utf8()..).unwrap_or_default();
        let end = after.find('›').unwrap_or(after.len());
        let text = after.get(..end).unwrap_or_default();
        out.push_str(&format!("<m:r><m:t>{text}</m:t></m:r>"));
        rest = after.get(end + '›'.len_utf8()..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

fn latex(body: &str) -> String {
    let xml = format!("{OPEN}{}</m:oMath>", runs(body));
    inline(parse(xml.as_bytes(), &Limits::default()).unwrap().root())
}

cases! {
    latex;
    superscript: r#"<m:sSup><m:e>‹x›</m:e><m:sup>‹2›</m:sup></m:sSup>"# => r#"x^{2}"#;
    a_wide_base_is_grouped: r#"<m:sSup><m:e>‹ab›</m:e><m:sup>‹2›</m:sup></m:sSup>"# => r#"{ab}^{2}"#;
    subscript: r#"<m:sSub><m:e>‹x›</m:e><m:sub>‹i›</m:sub></m:sSub>"# => r#"x_{i}"#;
    sub_and_superscript:
        r#"<m:sSubSup><m:e>‹x›</m:e><m:sub>‹i›</m:sub><m:sup>‹2›</m:sup></m:sSubSup>"#
        => r#"x_{i}^{2}"#;
    pre_script:
        r#"<m:sPre><m:sub>‹a›</m:sub><m:sup>‹b›</m:sup><m:e>‹X›</m:e></m:sPre>"#
        => r#"{}_{a}^{b}{X}"#;
    fraction: r#"<m:f><m:num>‹a›</m:num><m:den>‹b›</m:den></m:f>"# => r#"\frac{a}{b}"#;
    linear_fraction:
        r#"<m:f><m:fPr><m:type m:val="lin"/></m:fPr><m:num>‹a›</m:num><m:den>‹b›</m:den></m:f>"#
        => r#"{a}/{b}"#;
    fraction_without_bar:
        r#"<m:f><m:fPr><m:type m:val="noBar"/></m:fPr><m:num>‹n›</m:num><m:den>‹k›</m:den></m:f>"#
        => r#"\genfrac{}{}{0pt}{}{n}{k}"#;
    skewed_fraction:
        r#"<m:f><m:fPr><m:type m:val="skw"/></m:fPr><m:num>‹a›</m:num><m:den>‹b›</m:den></m:f>"#
        => r#"\frac{a}{b}"#;
    square_root:
        r#"<m:rad><m:radPr><m:degHide m:val="1"/></m:radPr><m:deg/><m:e>‹x›</m:e></m:rad>"#
        => r#"\sqrt{x}"#;
    root_with_degree: r#"<m:rad><m:deg>‹3›</m:deg><m:e>‹x›</m:e></m:rad>"# => r#"\sqrt[3]{x}"#;
    a_prime_after_a_space_and_a_prime_starts_anew: "‹x'›‹ '›" => "x' {}'";
    a_base_that_writes_nothing_is_an_empty_group:
        "<m:sSup><m:e>‹x›</m:e><m:sup>‹2›</m:sup></m:sSup><m:sSub><m:e>‹\u{2061}›</m:e><m:sub>‹1›</m:sub></m:sSub>"
        => "x^{2}{}_{1}";
    root_with_empty_degree: r#"<m:rad><m:deg/><m:e>‹x›</m:e></m:rad>"# => r#"\sqrt{x}"#;
    sum_with_limits:
        r#"<m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub>‹i=1›</m:sub><m:sup>‹n›</m:sup><m:e>‹i›</m:e></m:nary>"#
        => r#"\sum_{i=1}^{n}{i}"#;
    integral_is_the_default:
        r#"<m:nary><m:sub>‹0›</m:sub><m:sup>‹1›</m:sup><m:e>‹f›</m:e></m:nary>"#
        => r#"\int_{0}^{1}{f}"#;
    hidden_limits_are_dropped:
        r#"<m:nary><m:naryPr><m:chr m:val="∏"/><m:subHide m:val="1"/><m:supHide/></m:naryPr><m:sub>‹i›</m:sub><m:sup>‹n›</m:sup><m:e>‹a›</m:e></m:nary>"#
        => r#"\prod{a}"#;
    union_operator:
        r#"<m:nary><m:naryPr><m:chr m:val="⋃"/></m:naryPr><m:sub>‹i›</m:sub><m:sup/><m:e>‹A›</m:e></m:nary>"#
        => r#"\bigcup_{i}{A}"#;
    default_delimiters: r#"<m:d><m:e>‹x›</m:e></m:d>"# => r#"\left(x\right)"#;
    brackets_and_separator:
        r#"<m:d><m:dPr><m:begChr m:val="["/><m:endChr m:val="]"/><m:sepChr m:val=","/></m:dPr><m:e>‹a›</m:e><m:e>‹b›</m:e></m:d>"#
        => r#"\left[a,b\right]"#;
    a_named_delimiter_stays_apart_from_the_next_letter:
        r#"<m:d><m:dPr><m:begChr m:val="⌊"/><m:endChr m:val="⌋"/></m:dPr><m:e>‹x›</m:e></m:d>"#
        => r#"\left\lfloor x\right\rfloor"#;
    a_character_that_cannot_stretch_stands_beside_the_fence:
        r#"<m:d><m:dPr><m:begChr m:val="!"/><m:endChr m:val="~"/><m:sepChr m:val=";"/></m:dPr><m:e>‹a›</m:e><m:e>‹b›</m:e></m:d>"#
        => r#"!\left.a;b\right.\sim"#;
    default_separator: r#"<m:d><m:e>‹a›</m:e><m:e>‹b›</m:e></m:d>"# => r#"\left(a\middle|b\right)"#;
    empty_delimiter_is_a_dot:
        r#"<m:d><m:dPr><m:begChr m:val="{"/><m:endChr m:val=""/></m:dPr><m:e>‹x›</m:e></m:d>"#
        => r#"\left\{x\right."#;
    matrix:
        r#"<m:m><m:mr><m:e>‹a›</m:e><m:e>‹b›</m:e></m:mr><m:mr><m:e>‹c›</m:e><m:e>‹d›</m:e></m:mr></m:m>"#
        => r#"\begin{matrix} a & b \\ c & d \end{matrix}"#;
    equation_array_aligns_rows_without_marks:
        r#"<m:eqArr><m:e>‹x=1›</m:e><m:e>‹y=2›</m:e></m:eqArr>"#
        => r#"\begin{aligned} &x=1 \\ &y=2 \end{aligned}"#;
    equation_array_keeps_its_marks:
        r#"<m:eqArr><m:e>‹x&amp;=1›</m:e><m:e>‹y&amp;=2›</m:e></m:eqArr>"#
        => r#"\begin{aligned} x&=1 \\ y&=2 \end{aligned}"#;
    known_function: r#"<m:func><m:fName>‹sin›</m:fName><m:e>‹x›</m:e></m:func>"# => r#"\sin{x}"#;
    unknown_function:
        r#"<m:func><m:fName>‹sgn›</m:fName><m:e>‹x›</m:e></m:func>"#
        => r#"\operatorname{sgn}{x}"#;
    accent_defaults_to_a_hat: r#"<m:acc><m:e>‹x›</m:e></m:acc>"# => r#"\hat{x}"#;
    vector_accent: r#"<m:acc><m:accPr><m:chr m:val="⃗"/></m:accPr><m:e>‹v›</m:e></m:acc>"# => r#"\vec{v}"#;
    tilde_accent:
        r#"<m:acc><m:accPr><m:chr m:val="~"/></m:accPr><m:e>‹n›</m:e></m:acc>"#
        => r#"\tilde{n}"#;
    overbar:
        r#"<m:bar><m:barPr><m:pos m:val="top"/></m:barPr><m:e>‹x›</m:e></m:bar>"#
        => r#"\overline{x}"#;
    underbar:
        r#"<m:bar><m:barPr><m:pos m:val="bot"/></m:barPr><m:e>‹x›</m:e></m:bar>"#
        => r#"\underline{x}"#;
    lower_limit: r#"<m:limLow><m:e>‹x›</m:e><m:lim>‹k›</m:lim></m:limLow>"# => r#"\underset{k}{x}"#;
    upper_limit: r#"<m:limUpp><m:e>‹x›</m:e><m:lim>‹k›</m:lim></m:limUpp>"# => r#"\overset{k}{x}"#;
    limit_of_a_function:
        r#"<m:limLow><m:e>‹lim›</m:e><m:lim>‹x→0›</m:lim></m:limLow>"#
        => r#"\lim_{x\rightarrow0}"#;
    underbrace:
        r#"<m:groupChr><m:groupChrPr><m:chr m:val="⏟"/></m:groupChrPr><m:e>‹abc›</m:e></m:groupChr>"#
        => r#"\underbrace{abc}"#;
    overbrace:
        r#"<m:groupChr><m:groupChrPr><m:chr m:val="⏞"/><m:pos m:val="top"/></m:groupChrPr><m:e>‹abc›</m:e></m:groupChr>"#
        => r#"\overbrace{abc}"#;
    other_group_character:
        r#"<m:groupChr><m:groupChrPr><m:chr m:val="→"/></m:groupChrPr><m:e>‹ab›</m:e></m:groupChr>"#
        => r#"\underset{\rightarrow}{ab}"#;
    box_shows_its_content: r#"<m:box><m:e>‹x›</m:e></m:box>"# => r#"x"#;
    border_box_shows_its_content: r#"<m:borderBox><m:e>‹x›</m:e></m:borderBox>"# => r#"x"#;
    phantom_shows_its_content: r#"<m:phant><m:e>‹x›</m:e></m:phant>"# => r#"x"#;
    unknown_elements_show_their_children: r#"<m:other><m:e>‹x›</m:e></m:other>"# => r#"x"#;
    greek_and_operators: r#"‹α±β≤γ›"# => r#"\alpha\pm\beta\leq\gamma"#;
    a_command_before_a_brace_needs_no_space: r#"<m:sSup><m:e>‹α›</m:e><m:sup>‹2›</m:sup></m:sSup>"# => r#"\alpha^{2}"#;
    latex_specials_are_escaped:
        r#"<m:r><m:t>a#b$c%d&amp;e_f{g}h~i^j\k</m:t></m:r>"#
        => r#"a\#b\$c\%d\&e\_f\{g\}h\sim i\hat{}j\backslash k"#;
    a_normal_word_is_text: r#"<m:r><m:rPr><m:nor/></m:rPr><m:t>if</m:t></m:r>"# => r#"\text{if}"#;
    a_plain_word_is_text: r#"<m:r><m:rPr><m:sty m:val="p"/></m:rPr><m:t>rate</m:t></m:r>"# => r#"\text{rate}"#;
    a_plain_function_name_is_a_command: r#"<m:r><m:rPr><m:sty m:val="p"/></m:rPr><m:t>cos</m:t></m:r>"# => r#"\cos"#;
    a_plain_letter_is_not_text: r#"<m:r><m:rPr><m:sty m:val="p"/></m:rPr><m:t>x</m:t></m:r>"# => r#"x"#;
    deleted_runs_are_skipped:
        r#"<w:del xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:r><w:t>gone</w:t></w:r></w:del>‹kept›"#
        => r#"kept"#;
    an_empty_equation_is_empty: r#"<m:sSup><m:e/><m:sup/></m:sSup>"# => r#"{}^{}"#;
    equation_array_aligns_only_on_marks_at_its_own_level:
        r#"<m:eqArr><m:e><m:f><m:num>‹a&amp;b›</m:num><m:den>‹c›</m:den></m:f>‹=1›</m:e><m:e>‹y&amp;=2›</m:e></m:eqArr>"#
        => r#"\begin{aligned} &\frac{a\&b}{c}=1 \\ y&=2 \end{aligned}"#;
}

#[test]
fn a_degree_holding_a_bracket_or_a_group_is_one_group() {
    let body = r#"<m:rad><m:deg>‹]›</m:deg><m:e>‹x›</m:e></m:rad>"#;
    assert_eq!(latex(body), r#"\sqrt[{]}]{x}"#);
    let body = r#"<m:rad><m:deg><m:f><m:num>‹1›</m:num><m:den>‹2›</m:den></m:f></m:deg><m:e>‹x›</m:e></m:rad>"#;
    assert_eq!(latex(body), r#"\sqrt[{\frac{1}{2}}]{x}"#);
}

#[test]
fn a_base_that_ends_in_a_prime_is_a_group() {
    let body = r#"<m:sSup><m:e>‹'›</m:e><m:sup>‹2›</m:sup></m:sSup>"#;
    assert_eq!(latex(body), r#"{'}^{2}"#);
    let body = r#"<m:sSup><m:e>‹°›</m:e><m:sup>‹2›</m:sup></m:sSup>"#;
    assert_eq!(latex(body), r#"{{}^{\circ}}^{2}"#);
}

#[test]
fn a_degree_sign_is_a_closed_atom_and_a_prime_after_a_superscript_starts_anew() {
    let body = r#"<m:r><m:t>x°°'</m:t></m:r>"#;
    assert_eq!(latex(body), r#"x{{}^{\circ}}{{}^{\circ}}'"#);
    let body = r#"<m:sSub><m:e>‹x›</m:e><m:sub>‹a›</m:sub></m:sSub><m:r><m:t>'</m:t></m:r>"#;
    assert_eq!(latex(body), r#"x_{a}'"#);
    let body = r#"<m:sSup><m:e>‹x›</m:e><m:sup>‹2›</m:sup></m:sSup><m:r><m:t>'</m:t></m:r>"#;
    assert_eq!(latex(body), r#"x^{2}{}'"#);
}

#[test]
fn operator_names_escape_specials() {
    let body = r#"<m:func><m:fName><m:r><m:t>a_b</m:t></m:r></m:fName><m:e/></m:func>"#;
    assert_eq!(latex(body), r#"\operatorname{a\_b}{}"#);
    let body = r#"<m:func><m:fName><m:r><m:t>a^b\c</m:t></m:r></m:fName><m:e/></m:func>"#;
    assert_eq!(latex(body), r#"\operatorname{a\hat{}b\backslash c}{}"#);
}

#[test]
fn a_row_that_opens_with_a_bracket_is_not_an_option() {
    let array = r#"<m:eqArr><m:e>‹[a&amp;=b]›</m:e><m:e>‹[c›</m:e></m:eqArr>"#;
    assert_eq!(
        latex(array),
        r#"\begin{aligned} {[}a&=b] \\ &{[}c \end{aligned}"#
    );
    let matrix = r#"<m:m><m:mr><m:e>‹[a›</m:e></m:mr><m:mr><m:e>‹[b›</m:e></m:mr></m:m>"#;
    assert_eq!(latex(matrix), r#"\begin{matrix} [a \\ {[}b \end{matrix}"#);
}

cases! {
    display;
    display_lines_are_joined:
        parse(r#"<m:oMathPara xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:oMath><m:r><m:t>a</m:t></m:r></m:oMath><m:oMath/><m:oMath><m:r><m:t>b</m:t></m:r></m:oMath></m:oMathPara>"#.as_bytes(), &Limits::default()).unwrap().root()
        => "a \\\\ b";
    a_display_line_that_opens_with_a_bracket_is_not_an_option:
        parse(r#"<m:oMathPara xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:oMath><m:r><m:t>a</m:t></m:r></m:oMath><m:oMath><m:r><m:t>[3pt]</m:t></m:r></m:oMath></m:oMathPara>"#.as_bytes(), &Limits::default()).unwrap().root()
        => "a \\\\ {[}3pt]";
}

#[test]
fn deep_nesting_translates_in_linear_output() {
    let depth = 200;
    let mut body = String::from("<m:r><m:t>x</m:t></m:r>");
    for _ in 0..depth {
        body = format!("<m:sSup><m:e>{body}</m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup>");
    }
    let xml = format!("{OPEN}{body}</m:oMath>");
    let limits = Limits {
        max_depth: 4096,
        ..Limits::default()
    };

    let tree = parse(xml.as_bytes(), &limits).unwrap();

    assert!(inline(tree.root()).len() < xml.len());
}
