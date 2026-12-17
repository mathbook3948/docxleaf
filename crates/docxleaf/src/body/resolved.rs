use std::collections::HashMap;

use crate::model::Role;
use crate::styles::CharacterRun;
use crate::styles::ParagraphFacts;
use crate::styles::RunBase;
use crate::styles::Styles;
use crate::styles::Toggles;
use crate::styles::conveys_look;

pub(super) struct ResolvedStyles<'r> {
    styles: &'r Styles,
    characters: Memo<CharacterRun>,
    paragraph_runs: Memo<RunBase>,
    role_paragraph_runs: Memo<RunBase>,
    tables: Memo<Toggles>,
    paragraphs: Memo<ParagraphFacts>,
}

impl<'r> ResolvedStyles<'r> {
    pub(super) fn new(styles: &'r Styles) -> Self {
        Self {
            styles,
            characters: Memo::default(),
            paragraph_runs: Memo::default(),
            role_paragraph_runs: Memo::default(),
            tables: Memo::default(),
            paragraphs: Memo::default(),
        }
    }

    pub(super) fn character(&mut self, id: Option<&str>) -> CharacterRun {
        let styles = self.styles;
        self.characters.get(id, |id| styles.character(id))
    }

    pub(super) fn paragraph_run(&mut self, id: Option<&str>, role: &Role) -> RunBase {
        let styles = self.styles;
        let runs = if conveys_look(role) {
            &mut self.role_paragraph_runs
        } else {
            &mut self.paragraph_runs
        };
        runs.get(id, |id| styles.paragraph_run(id, role))
    }

    pub(super) fn table_toggles(&mut self, id: Option<&str>) -> Toggles {
        let styles = self.styles;
        self.tables.get(id, |id| styles.table_toggles(id))
    }

    pub(super) fn paragraph(&mut self, id: &str) -> ParagraphFacts {
        let styles = self.styles;
        self.paragraphs.by_id(id, |id| styles.paragraph(id))
    }

    pub(super) fn is_code_font(&self, font: &str) -> bool {
        self.styles.is_code_font(font)
    }
}

struct Memo<T> {
    plain: Option<T>,
    by_id: HashMap<String, T>,
}

impl<T> Default for Memo<T> {
    fn default() -> Self {
        Self {
            plain: None,
            by_id: HashMap::new(),
        }
    }
}

impl<T: Clone> Memo<T> {
    fn get(&mut self, id: Option<&str>, resolve: impl FnOnce(Option<&str>) -> T) -> T {
        match id {
            Some(id) => self.by_id(id, |id| resolve(Some(id))),
            None => self.plain.get_or_insert_with(|| resolve(None)).clone(),
        }
    }

    fn by_id(&mut self, id: &str, resolve: impl FnOnce(&str) -> T) -> T {
        if let Some(cached) = self.by_id.get(id) {
            return cached.clone();
        }
        let resolved = resolve(id);
        self.by_id.insert(id.to_string(), resolved.clone());
        resolved
    }
}
