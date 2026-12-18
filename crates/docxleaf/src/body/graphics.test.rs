use crate::body::tests::drawing;
use crate::body::tests::run_of;
use crate::fixture::docx_with;
use crate::fixture::markdown;
use crate::fixture::markdown_with;
use crate::fixture::p;
use crate::fixture::read_docx;
use crate::model::Block;
use crate::model::Paragraph;
use crate::model::Role;

const DIAGRAM_NS: &str = r#"xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main""#;

const CHART_NS: &str = r#"xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main""#;

const DIAGRAM_RELATIONSHIP: &str = r#"<Relationship Id="rIdDgm" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramData" Target="diagrams/data1.xml"/>"#;

const CHART_RELATIONSHIP: &str = r#"<Relationship Id="rIdChart" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart" Target="charts/chart1.xml"/>"#;

fn diagram_drawing(id: &str) -> String {
    run_of(&drawing(
        "inline",
        "",
        &format!(
            r#"<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/diagram"><dgm:relIds xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" r:dm="{id}"/></a:graphicData></a:graphic>"#
        ),
    ))
}

fn chart_drawing(id: &str) -> String {
    run_of(&drawing(
        "inline",
        "",
        &format!(
            r#"<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="{id}"/></a:graphicData></a:graphic>"#
        ),
    ))
}

fn diagram_part(content: &str) -> String {
    format!(r#"<dgm:dataModel {DIAGRAM_NS}>{content}</dgm:dataModel>"#)
}

fn diagram_point(id: &str, kind: &str, text: &str) -> String {
    let kind = if kind.is_empty() {
        String::new()
    } else {
        format!(r#" type="{kind}""#)
    };
    format!(
        r#"<dgm:pt modelId="{id}"{kind}><dgm:t><a:bodyPr/><a:p><a:r><a:t>{text}</a:t></a:r></a:p></dgm:t></dgm:pt>"#
    )
}

fn connection(source: &str, destination: &str, order: &str) -> String {
    format!(r#"<dgm:cxn srcId="{source}" destId="{destination}" srcOrd="{order}"/>"#)
}

fn chart_part(chart: &str) -> String {
    format!(r#"<c:chartSpace {CHART_NS}><c:chart>{chart}</c:chart></c:chartSpace>"#)
}

fn series(name: &str, categories: &str, values: &str) -> String {
    format!(
        r#"<c:ser><c:tx><c:strRef><c:strCache><c:pt idx="0"><c:v>{name}</c:v></c:pt></c:strCache></c:strRef></c:tx><c:cat><c:strRef><c:strCache>{categories}</c:strCache></c:strRef></c:cat><c:val><c:numRef><c:numCache>{values}</c:numCache></c:numRef></c:val></c:ser>"#
    )
}

fn point(index: &str, value: &str) -> String {
    format!(r#"<c:pt idx="{index}"><c:v>{value}</c:v></c:pt>"#)
}

fn markdown_with_graphic(body: &str, relationship: &str, path: &str, part: &str) -> String {
    markdown_with(body, &[("rels", relationship), (path, part)])
}

#[test]
fn a_diagram_becomes_a_nested_list_after_its_paragraph() {
    let points = [
        diagram_point("doc", "doc", ""),
        diagram_point("a", "", "Alpha"),
        diagram_point("b", "node", "Beta"),
        diagram_point("c", "", "Gamma"),
        diagram_point("d", "", "Delta"),
        diagram_point("e", "asst", "Aide"),
        diagram_point("f", "future", "Kept"),
        diagram_point("t", "sibTrans", "Hidden"),
        diagram_point("u", "parTrans", "Hidden"),
        diagram_point("p", "pres", "Hidden too"),
    ]
    .concat();
    let connections = [
        connection("doc", "b", "1"),
        connection("doc", "a", "0"),
        connection("a", "c", "0"),
        connection("c", "d", "0"),
        connection("d", "a", "0"),
        connection("a", "e", "1"),
        connection("b", "f", "0"),
        connection("a", "t", "2"),
        connection("a", "u", "3"),
        r#"<dgm:cxn srcId="a" destId="p" type="presOf" srcOrd="0"/>"#.to_string(),
    ]
    .concat();
    let part = diagram_part(&format!(
        "<dgm:ptLst>{points}</dgm:ptLst><dgm:cxnLst>{connections}</dgm:cxnLst>"
    ));

    assert_eq!(
        markdown_with_graphic(
            &diagram_drawing("rIdDgm"),
            DIAGRAM_RELATIONSHIP,
            "word/diagrams/data1.xml",
            &part
        ),
        "- Alpha\n  - Gamma\n    - Delta\n  - Aide\n- Beta\n  - Kept\n"
    );
}

#[test]
fn diagram_points_without_text_keep_the_depth_of_their_children() {
    let points = [
        diagram_point("doc", "doc", ""),
        diagram_point("a", "", ""),
        diagram_point("b", "", "Inner"),
        diagram_point("x", "", "Loose"),
    ]
    .concat();
    let connections = [connection("doc", "a", "0"), connection("a", "b", "0")].concat();
    let part = diagram_part(&format!(
        "<dgm:ptLst>{points}</dgm:ptLst><dgm:cxnLst>{connections}</dgm:cxnLst>"
    ));

    let document = read_docx(&docx_with(
        &diagram_drawing("rIdDgm"),
        &[
            ("rels", DIAGRAM_RELATIONSHIP),
            ("word/diagrams/data1.xml", &part),
        ],
    ));

    let depths: Vec<u8> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph(Paragraph {
                role: Role::ListItem { depth, .. },
                ..
            }) => Some(*depth),
            _ => None,
        })
        .collect();
    assert_eq!(depths, [1, 0]);
}

#[test]
fn a_diagram_part_is_rendered_once_however_many_drawings_use_it() {
    let points = [
        diagram_point("doc", "doc", ""),
        diagram_point("a", "", "Alpha"),
    ]
    .concat();
    let part = diagram_part(&format!(
        "<dgm:ptLst>{points}</dgm:ptLst><dgm:cxnLst>{}</dgm:cxnLst>",
        connection("doc", "a", "0")
    ));
    let body = diagram_drawing("rIdDgm") + &diagram_drawing("rIdDgm");

    assert_eq!(
        markdown_with_graphic(
            &body,
            DIAGRAM_RELATIONSHIP,
            "word/diagrams/data1.xml",
            &part
        ),
        "- Alpha\n"
    );
}

#[test]
fn a_bar_chart_becomes_a_title_and_a_table() {
    let first = series(
        "Sales",
        &(point("0", "North") + &point("2", "West") + &point("1", "South")),
        &(point("0", "1.5") + &point("1", "2")),
    );
    let second = series(
        "",
        &(point("0", "North") + &point("1", "South")),
        &(point("2", "7") + &point("0", "3")),
    );
    let part = chart_part(&format!(
        r#"<c:title><c:tx><c:rich><a:p><a:r><a:t>Revenue</a:t></a:r></a:p><a:p><a:r><a:t>by region</a:t></a:r></a:p></c:rich></c:tx></c:title><c:plotArea><c:barChart>{first}{second}</c:barChart></c:plotArea>"#
    ));

    assert_eq!(
        markdown_with_graphic(
            &chart_drawing("rIdChart"),
            CHART_RELATIONSHIP,
            "word/charts/chart1.xml",
            &part
        ),
        "**Revenue by region**\n\n|  | Sales | Series 2 |\n| --- | --- | --- |\n| North | 1.5 | 3 |\n| South | 2 |\n| West |  | 7 |\n"
    );
}

fn axis(kind: &str, extra: &str, title: &str) -> String {
    format!(
        r#"<c:{kind}><c:axId val="1"/>{extra}<c:title><c:tx><c:rich><a:p><a:r><a:t>{title}</a:t></a:r></a:p></c:rich></c:tx></c:title></c:{kind}>"#
    )
}

fn chart_markdown(part: &str) -> String {
    markdown_with_graphic(
        &chart_drawing("rIdChart"),
        CHART_RELATIONSHIP,
        "word/charts/chart1.xml",
        part,
    )
}

#[test]
fn axis_titles_head_the_category_column_and_follow_the_table() {
    let one = series("Sales", &point("0", "North"), &point("0", "4"));
    let part = chart_part(&format!(
        "<c:plotArea><c:barChart>{one}</c:barChart>{}{}{}{}</c:plotArea>",
        axis("catAx", "", "Region"),
        axis("valAx", r#"<c:axPos val="l"/>"#, "Units"),
        axis("valAx", r#"<c:delete val="1"/>"#, "Hidden"),
        axis("serAx", "", "Year"),
    ));

    assert_eq!(
        chart_markdown(&part),
        "| Region | Sales |\n| --- | --- |\n| North | 4 |\n\n*Value axis:* Units\n\n*Series axis:* Year\n"
    );
}

#[test]
fn a_chart_without_series_still_names_its_category_axis() {
    let part = chart_part(&format!(
        "<c:plotArea><c:barChart/>{}{}</c:plotArea>",
        axis("catAx", "", "Region"),
        axis("valAx", "", "Units"),
    ));

    assert_eq!(
        chart_markdown(&part),
        "*Category axis:* Region\n\n*Value axis:* Units\n"
    );
}

#[test]
fn a_scatter_chart_puts_its_horizontal_value_axis_over_the_x_column() {
    let one = format!(
        r#"<c:ser><c:tx><c:v>Fit</c:v></c:tx><c:xVal><c:numRef><c:numCache>{}</c:numCache></c:numRef></c:xVal><c:yVal><c:numRef><c:numCache>{}</c:numCache></c:numRef></c:yVal></c:ser>"#,
        point("0", "1"),
        point("0", "9")
    );
    let part = chart_part(&format!(
        "<c:plotArea><c:scatterChart>{one}</c:scatterChart>{}{}</c:plotArea>",
        axis("valAx", r#"<c:axPos val="l"/>"#, "Speed"),
        axis("valAx", r#"<c:axPos val="b"/>"#, "Time"),
    ));

    assert_eq!(
        chart_markdown(&part),
        "| Time | Fit |\n| --- | --- |\n| 1 | 9 |\n\n*Value axis:* Speed\n"
    );
}

#[test]
fn a_multi_level_category_names_its_outer_group_on_the_first_leaf() {
    let categories = [
        "<c:lvl>",
        &point("2", "NY"),
        &point("0", "LA"),
        &point("1", "SF"),
        "</c:lvl><c:lvl>",
        &point("0", "West"),
        &point("2", "East"),
        "</c:lvl><c:lvl>",
        &point("0", "US"),
        &point("9", "Lost"),
        "</c:lvl>",
    ]
    .concat();
    let part = chart_part(&format!(
        r#"<c:plotArea><c:barChart><c:ser><c:cat><c:multiLvlStrRef><c:multiLvlStrCache>{categories}</c:multiLvlStrCache></c:multiLvlStrRef></c:cat><c:val><c:numRef><c:numCache>{}</c:numCache></c:numRef></c:val></c:ser></c:barChart></c:plotArea>"#,
        point("0", "1") + &point("1", "2") + &point("2", "3")
    ));

    assert_eq!(
        markdown_with_graphic(
            &chart_drawing("rIdChart"),
            CHART_RELATIONSHIP,
            "word/charts/chart1.xml",
            &part
        ),
        "|  | Series 1 |\n| --- | --- |\n| US / West / LA | 1 |\n| SF | 2 |\n| East / NY | 3 |\n"
    );
}

#[test]
fn a_chart_title_can_come_from_a_string_cache() {
    let part = chart_part(
        r#"<c:title><c:tx><c:strRef><c:strCache><c:pt idx="0"><c:v>Cached</c:v></c:pt></c:strCache></c:strRef></c:tx></c:title>"#,
    );

    assert_eq!(
        markdown_with_graphic(
            &chart_drawing("rIdChart"),
            CHART_RELATIONSHIP,
            "word/charts/chart1.xml",
            &part
        ),
        "**Cached**\n"
    );
}

#[test]
fn a_hostile_chart_index_allocates_one_row() {
    let part = chart_part(&format!(
        "<c:plotArea><c:lineChart>{}</c:lineChart></c:plotArea>",
        series(
            "S",
            &point("4000000000", "late"),
            &(point("4000000000", "9") + &point("99999999999999999999999", "skipped")),
        )
    ));

    assert_eq!(
        markdown_with_graphic(
            &chart_drawing("rIdChart"),
            CHART_RELATIONSHIP,
            "word/charts/chart1.xml",
            &part
        ),
        "|  | S |\n| --- | --- |\n| late | 9 |\n"
    );
}

#[test]
fn a_missing_chart_part_leaves_only_the_image() {
    assert_eq!(
        markdown_with(&chart_drawing("rIdChart"), &[("rels", CHART_RELATIONSHIP)]),
        markdown(&chart_drawing("rIdNone"))
    );
}

#[test]
fn a_chart_in_a_header_is_read() {
    let part = chart_part(&format!(
        "<c:plotArea><c:pieChart>{}</c:pieChart></c:plotArea>",
        series("S", &point("0", "A"), &point("0", "5"))
    ));
    let header = chart_drawing("rIdChart");
    let relationships = CHART_RELATIONSHIP;
    let section =
        r#"<w:sectPr><w:headerReference w:type="default" r:id="rId-header1"/></w:sectPr>"#;
    let document = read_docx(&docx_with(
        &format!("{}{section}", p("body")),
        &[
            ("header1", &header),
            ("header1-rels", relationships),
            ("word/charts/chart1.xml", &part),
        ],
    ));

    let running = document.running.first().unwrap();
    let table = running
        .iter()
        .find_map(|block| match block {
            Block::Table(table) => Some(table),
            _ => None,
        })
        .unwrap();
    assert_eq!(table.rows.len(), 2);
}
