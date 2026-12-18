use std::collections::HashMap;

use crate::cfb;
use crate::error::Error;
use crate::math;
use crate::model::Block;
use crate::model::ImageTarget;
use crate::model::Inline;
use crate::model::Paragraph;
use crate::model::Role;
use crate::model::TextStyle;
use crate::package::Package;
use crate::package::Part;
use crate::package::PartKind;
use crate::xml::Element;
use crate::xml::Ns;

use super::Content;
use super::Piece;
use super::Reader;
use super::graphics;

pub(super) fn load_graphics(
    package: &mut Package<'_>,
    parts: &[&Part],
) -> Result<HashMap<String, Part>, Error> {
    let mut loaded: HashMap<String, Part> = HashMap::new();
    for part in parts {
        for kind in [PartKind::DiagramData, PartKind::Chart] {
            for name in part.related_part_names(kind) {
                if loaded.contains_key(&name) {
                    continue;
                }
                if let Some(graphic) = package.part_named(&name, kind)? {
                    loaded.insert(name, graphic);
                }
            }
        }
    }
    Ok(loaded)
}

pub(super) fn load_equations(package: &mut Package<'_>, parts: &[&Part]) -> Equations {
    let max_depth = package.limits().max_depth;
    let mut read = HashMap::new();
    let mut previews = HashMap::new();
    for part in parts {
        if !part.has_name("OLEObject") {
            continue;
        }
        let mut objects = Vec::new();
        collect_ole_objects(part.root(), &mut objects);
        for (holder, object) in objects {
            let Some(name) = equation_part(part, object) else {
                continue;
            };
            if !read.contains_key(&name) {
                let latex = package
                    .part_bytes(&name)
                    .ok()
                    .flatten()
                    .and_then(|bytes| cfb::stream(&bytes, "Equation Native", bytes.len()))
                    .and_then(|native| math::equation(&native, max_depth));
                read.insert(name.clone(), latex);
            }
            let Some(Some(latex)) = read.get(&name) else {
                continue;
            };
            if latex.len() > MAX_PREVIEW_LATEX {
                continue;
            }
            for preview in vml_images(part, holder) {
                if let Inline::Image {
                    target: Some(ImageTarget::Part(image)),
                    ..
                } = preview
                {
                    let preview = previews.entry(image).or_insert_with(|| Some(latex.clone()));
                    if preview.as_ref() != Some(latex) {
                        *preview = None;
                    }
                }
            }
        }
    }
    Equations {
        objects: read
            .into_iter()
            .filter_map(|(name, latex)| Some((name, latex?)))
            .collect(),
        previews: previews
            .into_iter()
            .filter_map(|(image, latex)| Some((image, latex?)))
            .collect(),
    }
}

fn collect_ole_objects<'e>(element: Element<'e>, objects: &mut Vec<(Element<'e>, Element<'e>)>) {
    for child in element.elements() {
        if child.is(Ns::Office, "OLEObject") {
            objects.push((element, child));
        } else {
            collect_ole_objects(child, objects);
        }
    }
}

fn equation_part(part: &Part, object: Element<'_>) -> Option<String> {
    object
        .attribute(Ns::None, "ProgID")
        .filter(|program| program.trim().starts_with("Equation."))?;
    part.embedding(object.attribute(Ns::R, "id")?)
}

pub(super) struct Equations {
    objects: HashMap<String, String>,
    previews: HashMap<String, String>,
}

const MAX_PREVIEW_LATEX: usize = 256;

fn find_graphic_data<'e>(element: Element<'e>, found: &mut Vec<Element<'e>>) {
    for child in element.elements() {
        if child.is(Ns::A, "graphicData") {
            found.push(child);
        } else {
            find_graphic_data(child, found);
        }
    }
}

fn find_text_boxes<'e>(element: Element<'e>, found: &mut Vec<Element<'e>>) {
    let mut contents = Vec::new();
    for child in element.elements() {
        if child.is(Ns::W, "txbxContent") {
            contents.push(child);
        } else {
            find_text_boxes(child, found);
        }
    }
    if element.ns() == Ns::Wps {
        found.extend(contents.pop());
    } else {
        found.extend(contents.into_iter().rev());
    }
}

fn descendant<'e>(
    element: Element<'e>,
    matches: &impl Fn(Element<'_>) -> bool,
) -> Option<Element<'e>> {
    element.elements().find_map(|child| {
        if matches(child) {
            Some(child)
        } else {
            descendant(child, matches)
        }
    })
}

fn non_empty(text: &str) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn drawing_images(part: &Part, drawing: Element<'_>) -> Vec<Inline> {
    let properties = descendant(drawing, &|element| element.is(Ns::Wp, "docPr"));
    if properties.is_some_and(is_decorative) {
        return Vec::new();
    }
    let drawing_alt = properties.and_then(alt_of).unwrap_or_default();
    let mut pictures = Vec::new();
    collect_pictures(drawing, None, &mut pictures);
    let target = |blip: Element<'_>| {
        let id = |name| blip.attribute(Ns::R, name);
        id("embed")
            .or_else(|| id("link"))
            .and_then(|id| part.image(id))
    };
    match pictures.as_slice() {
        [] => image(drawing_alt, None).into_iter().collect(),
        [(own_alt, blip)] => {
            let alt = if drawing_alt.is_empty() {
                own_alt.clone().unwrap_or_default()
            } else {
                drawing_alt
            };
            image(alt, target(*blip)).into_iter().collect()
        }
        several => several
            .iter()
            .filter_map(|(own_alt, blip)| {
                let alt = own_alt.clone().unwrap_or_else(|| drawing_alt.clone());
                image(alt, target(*blip))
            })
            .collect(),
    }
}

fn collect_pictures<'e>(
    element: Element<'e>,
    inherited: Option<&str>,
    pictures: &mut Vec<(Option<String>, Element<'e>)>,
) {
    let own = shape_properties(element);
    if own.is_some_and(is_decorative) {
        return;
    }
    let own_alt = own.and_then(alt_of);
    let alt = own_alt.as_deref().or(inherited);
    for child in element.elements() {
        if child.is(Ns::A, "blip") {
            pictures.push((alt.map(str::to_string), child));
        } else {
            collect_pictures(child, alt, pictures);
        }
    }
}

fn shape_properties(element: Element<'_>) -> Option<Element<'_>> {
    element.elements().find_map(|child| {
        if child.name() == "cNvPr" {
            Some(child)
        } else if child.name().starts_with("nv") {
            child.elements().find(|inner| inner.name() == "cNvPr")
        } else {
            None
        }
    })
}

fn alt_of(properties: Element<'_>) -> Option<String> {
    let attribute = |name| properties.attribute(Ns::None, name).and_then(non_empty);
    attribute("descr").or_else(|| attribute("title"))
}

fn is_decorative(properties: Element<'_>) -> bool {
    descendant(properties, &|element| element.name() == "decorative").is_some_and(|mark| {
        matches!(
            mark.attribute(Ns::None, "val").map(str::trim),
            Some("1" | "true")
        )
    })
}

fn vml_images(part: &Part, picture: Element<'_>) -> Vec<Inline> {
    let mut shapes = Vec::new();
    collect_vml_pictures(picture, &mut shapes);
    if shapes.is_empty() {
        let alt = descendant(picture, &|element| element.ns() == Ns::Vml)
            .and_then(|shape| shape.attribute(Ns::None, "alt"))
            .and_then(non_empty)
            .unwrap_or_default();
        return image(alt, None).into_iter().collect();
    }
    shapes
        .into_iter()
        .filter_map(|(shape, data)| {
            let alt = shape
                .attribute(Ns::None, "alt")
                .and_then(non_empty)
                .or_else(|| data.attribute(Ns::Office, "title").and_then(non_empty))
                .unwrap_or_default();
            let target = data.attribute(Ns::R, "id").and_then(|id| part.image(id));
            image(alt, target)
        })
        .collect()
}

fn collect_vml_pictures<'e>(element: Element<'e>, shapes: &mut Vec<(Element<'e>, Element<'e>)>) {
    for child in element.elements() {
        match child.child(Ns::Vml, "imagedata") {
            Some(data) if child.ns() == Ns::Vml => shapes.push((child, data)),
            _ => collect_vml_pictures(child, shapes),
        }
    }
}

fn text_paths(element: Element<'_>) -> Vec<String> {
    let mut texts = Vec::new();
    collect_text_paths(element, &mut texts);
    texts
}

fn collect_text_paths(element: Element<'_>, texts: &mut Vec<String>) {
    for child in element.elements() {
        if child.is(Ns::W, "txbxContent") {
            continue;
        }
        if child.ns() == Ns::Vml
            && let Some(path) = child.child(Ns::Vml, "textpath")
        {
            texts.extend(path.attribute(Ns::None, "string").and_then(non_empty));
        }
        collect_text_paths(child, texts);
    }
}

fn image(alt: String, target: Option<ImageTarget>) -> Option<Inline> {
    (!alt.is_empty() || target.is_some()).then_some(Inline::Image { alt, target })
}

impl<'e> Reader<'_, 'e> {
    pub(super) fn picture(&mut self, element: Element<'e>, content: &mut Content) {
        if element.is(Ns::W, "object")
            && let Some(latex) = self.embedded_equation(element)
        {
            content.push(
                &mut self.fields,
                Piece::Inline(Inline::Math {
                    latex,
                    display: false,
                }),
            );
            return;
        }
        let images = if element.is(Ns::W, "drawing") {
            drawing_images(self.part, element)
        } else {
            vml_images(self.part, element)
        };
        for image in images {
            let shown = self.preview_equation(image);
            content.push(&mut self.fields, Piece::Inline(shown));
        }
        if !element.is(Ns::W, "drawing") {
            for text in text_paths(element) {
                content.floating.push(Block::Paragraph(Paragraph {
                    role: Role::Body,
                    inlines: vec![Inline::Text {
                        text,
                        style: TextStyle::default(),
                    }],
                }));
            }
        }
        if element.is(Ns::W, "drawing") {
            let mut blocks = self.graphic_blocks(element);
            content.floating.append(&mut blocks);
        }
        self.text_boxes(element, content);
    }

    fn embedded_equation(&mut self, object: Element<'e>) -> Option<String> {
        let ole = object.child(Ns::Office, "OLEObject")?;
        let name = equation_part(self.part, ole)?;
        self.equations.objects.remove(&name)
    }

    fn preview_equation(&mut self, image: Inline) -> Inline {
        let latex = match &image {
            Inline::Image {
                target: Some(ImageTarget::Part(name)),
                ..
            } => self.equations.previews.get(name),
            _ => None,
        };
        let Some(latex) = latex else {
            return image;
        };
        let bytes = u64::try_from(latex.len()).unwrap_or(u64::MAX);
        let Some(left) = self.shown_bytes_left.checked_sub(bytes) else {
            return image;
        };
        self.shown_bytes_left = left;
        Inline::Math {
            latex: latex.clone(),
            display: false,
        }
    }

    fn graphic_blocks(&mut self, drawing: Element<'e>) -> Vec<Block> {
        let mut found = Vec::new();
        find_graphic_data(drawing, &mut found);
        let graphics = self.graphics;
        let mut blocks = Vec::new();
        for data in found {
            let (id, kind) = if let Some(ids) = data.child(Ns::Diagram, "relIds") {
                (ids.attribute(Ns::R, "dm"), PartKind::DiagramData)
            } else if let Some(chart) = data.child(Ns::Chart, "chart") {
                (chart.attribute(Ns::R, "id"), PartKind::Chart)
            } else {
                continue;
            };
            let Some(name) = id.and_then(|id| self.part.part_name(id, kind)) else {
                continue;
            };
            let Some(part) = graphics.get(&name) else {
                continue;
            };
            if !self.rendered_graphics.insert(name) {
                continue;
            }
            blocks.extend(match kind {
                PartKind::DiagramData => graphics::diagram_blocks(part.root()),
                _ => graphics::chart_blocks(part.root()),
            });
        }
        blocks
    }

    fn text_boxes(&mut self, element: Element<'e>, content: &mut Content) {
        let mut found = Vec::new();
        find_text_boxes(element, &mut found);
        for text_box in found {
            let mut blocks = self.isolated_blocks(self.part, text_box);
            content.floating.append(&mut blocks);
        }
    }
}

#[cfg(test)]
#[path = "pictures.test.rs"]
mod tests;
