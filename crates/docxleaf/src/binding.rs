use std::collections::HashMap;

use quick_xml::NsReader;
use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::Event;
use quick_xml::name::ResolveResult;

use crate::limits::Limits;
use crate::xml::decode;
use crate::xml::is_document_char;

const DATA_STORE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/customXml";

#[derive(Default)]
pub(crate) struct Stores {
    stores: Vec<Store>,
    by_id: HashMap<String, usize>,
}

impl Stores {
    pub(crate) fn add(&mut self, id: &str, store: Store) {
        let key = id.trim().to_ascii_uppercase();
        if self.by_id.contains_key(&key) {
            return;
        }
        self.by_id.insert(key, self.stores.len());
        self.stores.push(store);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.stores.is_empty()
    }

    pub(crate) fn value(
        &self,
        store_id: Option<&str>,
        prefixes: &str,
        xpath: &str,
    ) -> Option<&str> {
        let path = Path::parse(xpath, &Prefixes::parse(prefixes))?;
        let named = store_id
            .and_then(|id| self.by_id.get(&id.trim().to_ascii_uppercase()))
            .and_then(|index| self.stores.get(*index));
        match named {
            Some(store) => store.value(&path),
            None => self.stores.iter().find_map(|store| store.value(&path)),
        }
    }
}

struct Node {
    start: usize,
    end: usize,
    attributes: Vec<(String, String, String)>,
}

pub(crate) struct Store {
    text: String,
    nodes: Vec<Node>,
    children: HashMap<(usize, String, String), Vec<usize>>,
}

const DOCUMENT: usize = usize::MAX;

impl Store {
    pub(crate) fn parse(bytes: &[u8], limits: &Limits) -> Option<Self> {
        let text = decode(bytes).ok()?;
        let mut reader = NsReader::from_str(&text);
        let mut store = Store {
            text: String::new(),
            nodes: Vec::new(),
            children: HashMap::new(),
        };
        let mut open: Vec<usize> = Vec::new();
        loop {
            let (resolved, event) = reader.read_resolved_event().ok()?;
            let uri = namespace(&resolved);
            let empty = matches!(event, Event::Empty(_));
            match event {
                Event::Start(start) | Event::Empty(start) => {
                    if open.len() >= limits.max_depth {
                        return None;
                    }
                    let local = start.local_name().into_inner().to_string();
                    let mut attributes = Vec::new();
                    for attribute in start.attributes().flatten() {
                        let key = attribute.key.into_inner();
                        if key == "xmlns" || key.starts_with("xmlns:") {
                            continue;
                        }
                        let (attribute_ns, attribute_local) =
                            reader.resolver().resolve_attribute(attribute.key);
                        let value = attribute
                            .normalized_value(XmlVersion::Implicit1_0)
                            .ok()?
                            .into_owned();
                        attributes.push((
                            namespace(&attribute_ns),
                            attribute_local.into_inner().to_string(),
                            value,
                        ));
                    }
                    let index = store.nodes.len();
                    store.nodes.push(Node {
                        start: store.text.len(),
                        end: store.text.len(),
                        attributes,
                    });
                    let parent = open.last().copied().unwrap_or(DOCUMENT);
                    store
                        .children
                        .entry((parent, uri, local))
                        .or_default()
                        .push(index);
                    if !empty {
                        open.push(index);
                    }
                }
                Event::End(_) => {
                    let index = open.pop()?;
                    let end = store.text.len();
                    if let Some(node) = store.nodes.get_mut(index) {
                        node.end = end;
                    }
                }
                Event::Text(chunk) if !open.is_empty() => {
                    store.text.push_str(&chunk.xml10_content());
                }
                Event::CData(chunk) if !open.is_empty() => {
                    store.text.push_str(&chunk.xml10_content());
                }
                Event::GeneralRef(reference) if !open.is_empty() => {
                    match reference.resolve_char_ref().ok()? {
                        Some(character) => store.text.push(character),
                        None => store.text.push_str(resolve_predefined_entity(&reference)?),
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        open.is_empty().then_some(store)
    }

    pub(crate) fn item_id(&self) -> Option<&str> {
        let root = self
            .children
            .iter()
            .find_map(|((parent, uri, local), nodes)| {
                (*parent == DOCUMENT && uri == DATA_STORE && local == "datastoreItem")
                    .then(|| nodes.first())
                    .flatten()
            })?;
        self.nodes
            .get(*root)?
            .attributes
            .iter()
            .find(|(uri, local, _)| uri == DATA_STORE && local == "itemID")
            .map(|(_, _, value)| value.as_str())
    }

    fn value(&self, path: &Path) -> Option<&str> {
        let mut at = DOCUMENT;
        for step in &path.steps {
            let nodes = self
                .children
                .get(&(at, step.uri.clone(), step.local.clone()))?;
            at = *nodes.get(step.position)?;
        }
        let node = self.nodes.get(at)?;
        match &path.end {
            End::Text => self.text.get(node.start..node.end),
            End::Attribute(uri, local) => node
                .attributes
                .iter()
                .find(|(own_uri, own_local, _)| own_uri == uri && own_local == local)
                .map(|(_, _, value)| value.as_str()),
        }
    }
}

fn namespace(resolved: &ResolveResult<'_>) -> String {
    match resolved {
        ResolveResult::Bound(namespace) => namespace.0.to_string(),
        _ => String::new(),
    }
}

struct Prefixes {
    map: HashMap<String, String>,
}

impl Prefixes {
    fn parse(text: &str) -> Self {
        let mut map = HashMap::new();
        let mut rest = text;
        while let Some(at) = rest.find("xmlns:") {
            let after = rest.get(at + "xmlns:".len()..).unwrap_or_default();
            let Some(equals) = after.find('=') else {
                break;
            };
            let prefix = after.get(..equals).unwrap_or_default().trim();
            let value = after.get(equals + 1..).unwrap_or_default().trim_start();
            let Some(quote) = value
                .chars()
                .next()
                .filter(|quote| matches!(quote, '\'' | '"'))
            else {
                break;
            };
            let inner = value.get(1..).unwrap_or_default();
            let Some(close) = inner.find(quote) else {
                break;
            };
            map.insert(
                prefix.to_string(),
                inner.get(..close).unwrap_or_default().to_string(),
            );
            rest = inner.get(close + 1..).unwrap_or_default();
        }
        Self { map }
    }

    fn qualified(&self, name: &str) -> Option<(String, String)> {
        match name.split_once(':') {
            Some((prefix, local)) => Some((self.map.get(prefix)?.clone(), local.to_string())),
            None => Some((String::new(), name.to_string())),
        }
    }
}

struct Step {
    uri: String,
    local: String,
    position: usize,
}

enum End {
    Text,
    Attribute(String, String),
}

struct Path {
    steps: Vec<Step>,
    end: End,
}

impl Path {
    fn parse(xpath: &str, prefixes: &Prefixes) -> Option<Self> {
        let body = xpath.trim().strip_prefix('/')?;
        let mut steps = Vec::new();
        let mut end = End::Text;
        let parts: Vec<&str> = body.split('/').collect();
        for (index, part) in parts.iter().enumerate() {
            let part = part.trim();
            let last = index + 1 == parts.len();
            if last && part == "text()" && !steps.is_empty() {
                break;
            }
            if let Some(name) = part.strip_prefix('@') {
                if !last || steps.is_empty() {
                    return None;
                }
                let (uri, local) = match name.split_once(':') {
                    Some(_) => prefixes.qualified(name)?,
                    None => (String::new(), name.to_string()),
                };
                end = End::Attribute(uri, local);
                break;
            }
            let (name, position) = match part.split_once('[') {
                Some((name, predicate)) => {
                    let number: usize = predicate.strip_suffix(']')?.trim().parse().ok()?;
                    (name.trim(), number.checked_sub(1)?)
                }
                None => (part, 0),
            };
            if name.is_empty() || !name.chars().all(is_name_char) {
                return None;
            }
            let (uri, local) = prefixes.qualified(name)?;
            steps.push(Step {
                uri,
                local,
                position,
            });
        }
        (!steps.is_empty()).then_some(Self { steps, end })
    }
}

fn is_name_char(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, ':' | '_' | '-' | '.')
}

pub(crate) fn displayed(value: &str, multiline: bool) -> Vec<String> {
    let text = value.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = if multiline {
        text.split('\n').collect()
    } else {
        vec![text.as_str()]
    };
    lines
        .into_iter()
        .map(|line| {
            line.chars()
                .filter(|character| *character != '\n' && is_document_char(*character))
                .collect()
        })
        .collect()
}

#[cfg(test)]
#[path = "binding.test.rs"]
mod tests;
