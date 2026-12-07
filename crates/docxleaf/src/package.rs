use crate::error::Error;
use crate::error::ErrorKind;
use crate::limits::Limits;
use crate::xml;
use crate::xml::Element;
use crate::xml::Ns;
use crate::xml::TreeBudget;
use crate::zip::Archive;

const PACKAGE_RELATIONSHIPS: &str = "_rels/.rels";

#[derive(Debug)]
pub(crate) struct Package<'a> {
    archive: Archive<'a>,
    limits: Limits,
    budget: TreeBudget,
    main_part: String,
    relationships: Vec<Relationship>,
}

#[derive(Debug)]
pub(crate) struct Part {
    pub(crate) root: Element,
    folder: String,
    relationships: Vec<Relationship>,
}

#[derive(Clone, Debug)]
struct Relationship {
    id: String,
    kind: String,
    target: String,
    external: bool,
}

impl<'a> Package<'a> {
    pub(crate) fn open(bytes: &'a [u8], limits: &Limits) -> Result<Self, Error> {
        let mut archive = Archive::open(bytes, limits)?;
        let mut budget = TreeBudget::new(limits);
        let root_rels = archive
            .read(PACKAGE_RELATIONSHIPS)?
            .ok_or_else(|| missing(format!("the package has no {PACKAGE_RELATIONSHIPS} part")))?;
        let root_relationships = parse_relationships(&root_rels, limits, &mut budget)?;
        let main_target = root_relationships
            .iter()
            .find(|relationship| !relationship.external && relationship.is("officeDocument"))
            .ok_or_else(|| missing("the package has no officeDocument relationship"))?;
        let main_part = resolve("", &main_target.target);
        let relationships = match archive.read(&relationships_part(&main_part))? {
            Some(rels) => parse_relationships(&rels, limits, &mut budget)?,
            None => Vec::new(),
        };
        Ok(Self {
            archive,
            limits: limits.clone(),
            budget,
            main_part,
            relationships,
        })
    }

    pub(crate) fn main_document(&mut self) -> Result<Part, Error> {
        let bytes = self
            .archive
            .read(&self.main_part)?
            .ok_or_else(|| missing(format!("the package has no {} part", self.main_part)))?;
        let root = xml::parse_within(&bytes, &self.limits, &mut self.budget)?;
        Ok(Part {
            root,
            folder: directory(&self.main_part).to_string(),
            relationships: self.relationships.clone(),
        })
    }

    pub(crate) fn related_part(&mut self, kind: PartKind) -> Result<Option<Part>, Error> {
        let Some(relationship) = self
            .relationships
            .iter()
            .find(|relationship| !relationship.external && relationship.is(kind.suffix()))
        else {
            return Ok(None);
        };
        let name = resolve(directory(&self.main_part), &relationship.target);
        self.load(&name)
    }

    pub(crate) fn related_name(&self, from: &Part, id: &str, kind: PartKind) -> Option<String> {
        from.target(id, kind.suffix())
    }

    pub(crate) fn part_named(&mut self, name: &str) -> Result<Option<Part>, Error> {
        self.load(name)
    }

    fn load(&mut self, name: &str) -> Result<Option<Part>, Error> {
        let Some(bytes) = self.archive.read(name)? else {
            return Ok(None);
        };
        let root = xml::parse_within(&bytes, &self.limits, &mut self.budget)?;
        let relationships = match self.archive.read(&relationships_part(name))? {
            Some(rels) => parse_relationships(&rels, &self.limits, &mut self.budget)?,
            None => Vec::new(),
        };
        Ok(Some(Part {
            root,
            folder: directory(name).to_string(),
            relationships,
        }))
    }
}

impl Part {
    fn target(&self, id: &str, suffix: &str) -> Option<String> {
        let relationship = self.relationships.iter().find(|relationship| {
            relationship.id == id && !relationship.external && relationship.is(suffix)
        })?;
        Some(resolve(&self.folder, &relationship.target))
    }

    pub(crate) fn hyperlink(&self, id: &str) -> Option<&str> {
        self.relationships
            .iter()
            .find(|relationship| relationship.id == id && relationship.is("hyperlink"))
            .map(|relationship| relationship.target.as_str())
    }

    pub(crate) fn image(&self, id: &str) -> Option<String> {
        let relationship = self
            .relationships
            .iter()
            .find(|relationship| relationship.id == id && relationship.is("image"))?;
        Some(if relationship.external {
            relationship.target.clone()
        } else {
            resolve(&self.folder, &relationship.target)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PartKind {
    Styles,
    Numbering,
    Footnotes,
    Endnotes,
    Comments,
    CommentsExtended,
    Settings,
    Header,
    Footer,
}

impl PartKind {
    fn suffix(self) -> &'static str {
        match self {
            Self::Styles => "styles",
            Self::Numbering => "numbering",
            Self::Footnotes => "footnotes",
            Self::Endnotes => "endnotes",
            Self::Comments => "comments",
            Self::CommentsExtended => "commentsExtended",
            Self::Settings => "settings",
            Self::Header => "header",
            Self::Footer => "footer",
        }
    }
}

impl Relationship {
    fn is(&self, suffix: &str) -> bool {
        self.kind
            .strip_suffix(suffix)
            .is_some_and(|rest| rest.ends_with('/'))
    }
}

fn parse_relationships(
    bytes: &[u8],
    limits: &Limits,
    budget: &mut TreeBudget,
) -> Result<Vec<Relationship>, Error> {
    let root = xml::parse_within(bytes, limits, budget)?;
    if !root.is(Ns::Rels, "Relationships") {
        return Err(Error::new(
            ErrorKind::BadXml,
            "a relationships part has no Relationships root element",
        ));
    }
    Ok(root
        .elements()
        .filter(|element| element.is(Ns::Rels, "Relationship"))
        .map(|element| Relationship {
            id: attribute(element, "Id"),
            kind: attribute(element, "Type"),
            target: attribute(element, "Target"),
            external: element
                .attribute(Ns::None, "TargetMode")
                .is_some_and(|mode| mode.eq_ignore_ascii_case("External")),
        })
        .collect())
}

fn attribute(element: &Element, name: &str) -> String {
    element
        .attribute(Ns::None, name)
        .unwrap_or_default()
        .to_string()
}

fn directory(part: &str) -> &str {
    part.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn relationships_part(part: &str) -> String {
    let file = part.rsplit_once('/').map_or(part, |(_, file)| file);
    match directory(part) {
        "" => format!("_rels/{file}.rels"),
        folder => format!("{folder}/_rels/{file}.rels"),
    }
}

fn resolve(folder: &str, target: &str) -> String {
    let target = percent_decode(target);
    let (base, relative) = match target.strip_prefix('/') {
        Some(absolute) => ("", absolute),
        None => (folder, target.as_str()),
    };
    let mut segments: Vec<&str> = Vec::new();
    for segment in base.split('/').chain(relative.split('/')) {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    segments.join("/")
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let escaped = (byte == b'%')
            .then(|| bytes.get(at.saturating_add(1)..at.saturating_add(3)))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        match escaped {
            Some(value) => {
                decoded.push(value);
                at = at.saturating_add(3);
            }
            None => {
                decoded.push(byte);
                at = at.saturating_add(1);
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn missing(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::MissingPart, message)
}

#[cfg(test)]
#[path = "package.test.rs"]
mod tests;
