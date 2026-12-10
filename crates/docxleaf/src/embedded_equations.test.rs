use crate::fixture::compound;
use crate::fixture::docx_with_media;
use crate::fixture::read;

const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn equation_native(records: &[u8]) -> Vec<u8> {
    let mut body = vec![5, 1, 0, 6, 9];
    body.extend_from_slice(b"DSMT6\0");
    body.push(0);
    body.extend_from_slice(records);
    body.push(0);
    let mut bytes = vec![0u8; 28];
    bytes[0] = 28;
    bytes[8..12].copy_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    bytes.extend(body);
    bytes
}

fn x_squared() -> Vec<u8> {
    compound(
        "Equation Native",
        &equation_native(&[
            1, 0, 2, 0, 0x83, b'x', 0, 3, 0, 28, 0, 0, 1, 1, 1, 0, 2, 0, 0x88, b'2', 0, 0, 0, 0,
        ]),
    )
}

fn object(program: &str, ole: &str) -> String {
    format!(
        r#"<w:r><w:object xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office"><v:shape id="s1" style="width:20pt;height:12pt"><v:imagedata r:id="picture" o:title=""/></v:shape><o:OLEObject Type="Embed" ProgID="{program}" ShapeID="s1" DrawAspect="Content" ObjectID="_1" r:id="{ole}"/></w:object></w:r>"#
    )
}

fn markdown(body: &str, embedding: &[u8]) -> String {
    let relationships = format!(
        r#"<Relationship Id="picture" Type="{RELATIONSHIPS}/image" Target="media/image1.wmf"/><Relationship Id="ole1" Type="{RELATIONSHIPS}/oleObject" Target="embeddings/oleObject1.bin"/><Relationship Id="ole2" Type="{RELATIONSHIPS}/oleObject" Target="embeddings/oleObject1.bin"/>"#
    );
    let bytes = docx_with_media(
        body,
        &[("rels", &relationships)],
        &[
            ("word/media/image1.wmf", b"wmf"),
            ("word/embeddings/oleObject1.bin", embedding),
        ],
        "",
    );
    read(&bytes).unwrap().to_markdown().text
}

fn paragraph(runs: &str) -> String {
    format!(r#"<w:p><w:r><w:t xml:space="preserve">area </w:t></w:r>{runs}</w:p>"#)
}

#[test]
fn an_equation_object_reads_as_latex() {
    let text = markdown(&paragraph(&object("Equation.DSMT4", "ole1")), &x_squared());
    assert_eq!(text, "area $x^{2}$\n");
}

#[test]
fn an_equation_editor_3_object_reads_as_latex() {
    let text = markdown(&paragraph(&object("Equation.3", "ole1")), &x_squared());
    assert_eq!(text, "area $x^{2}$\n");
}

#[test]
fn other_embedded_objects_keep_their_picture() {
    let text = markdown(&paragraph(&object("Excel.Sheet.12", "ole1")), &x_squared());
    assert_eq!(text, "area ![](word/media/image1.wmf)\n");
}

#[test]
fn an_equation_that_cannot_be_read_keeps_its_picture() {
    for embedding in [
        b"not a compound file".to_vec(),
        compound("Contents", b"x"),
        compound("Equation Native", &equation_native(&[1, 0, 50])),
    ] {
        let text = markdown(&paragraph(&object("Equation.DSMT4", "ole1")), &embedding);
        assert_eq!(text, "area ![](word/media/image1.wmf)\n");
    }
}

#[test]
fn an_equation_part_shows_once() {
    let runs = object("Equation.DSMT4", "ole1") + &object("Equation.DSMT4", "ole2");
    let text = markdown(&paragraph(&runs), &x_squared());
    assert_eq!(text, "area $x^{2}$![](word/media/image1.wmf)\n");
}
