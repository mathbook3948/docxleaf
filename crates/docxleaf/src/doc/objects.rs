use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;

use crate::cfb::Compound;
use crate::math;

const POOL: &str = "ObjectPool";
const EQUATION: &str = "Equation Native";
const OLE1_NATIVE: &str = "\u{1}Ole10Native";
const OLE1_PROGRAM: &str = "\u{1}Ole10FmtProgID";
const PROGRAM_LIMIT: usize = 256;
const PREVIEW: &str = "\u{3}META";
const METAFILE_PICTURE: usize = 8;
const PLACEABLE: u32 = 0x9AC6_CDD7;
const MEMORY_METAFILE: u16 = 1;
const DISK_METAFILE: u16 = 2;
const METAFILE_HEADER_WORDS: u16 = 9;

pub(super) struct Objects<'c> {
    compound: &'c Compound<'c>,
    budget: Cell<usize>,
    max_depth: usize,
    read: RefCell<HashMap<u32, Option<String>>>,
}

impl<'c> Objects<'c> {
    pub(super) fn new(compound: &'c Compound<'c>, budget: usize, max_depth: usize) -> Self {
        Self {
            compound,
            budget: Cell::new(budget),
            max_depth,
            read: RefCell::new(HashMap::new()),
        }
    }

    pub(super) fn is_equation(&self, id: u32) -> bool {
        self.native(id).is_some()
    }

    pub(super) fn equation(&self, id: u32) -> Option<String> {
        if let Some(known) = self.read.borrow().get(&id) {
            let latex = known.as_ref()?;
            self.charge(latex.len())?;
            return Some(latex.clone());
        }
        let latex = self.decode(id);
        self.read.borrow_mut().insert(id, latex.clone());
        latex
    }

    fn decode(&self, id: u32) -> Option<String> {
        let (index, ole1) = self.native(id)?;
        let size = usize::try_from(self.compound.size(index)?).ok()?;
        self.charge(size)?;
        let native = self.compound.read(index, size)?;
        if ole1 {
            math::ole1_equation(&native, self.max_depth)
        } else {
            math::equation(&native, self.max_depth)
        }
    }

    fn charge(&self, size: usize) -> Option<()> {
        self.budget.set(self.budget.get().checked_sub(size)?);
        Some(())
    }

    fn native(&self, id: u32) -> Option<(usize, bool)> {
        let storage = format!("_{id}");
        if let Some(index) = self.compound.find(&[POOL, &storage, EQUATION]) {
            return Some((index, false));
        }
        let program = self.compound.find(&[POOL, &storage, OLE1_PROGRAM])?;
        let name = self.compound.read(program, PROGRAM_LIMIT)?;
        if !name.get(4..)?.starts_with(b"Equation") {
            return None;
        }
        Some((self.compound.find(&[POOL, &storage, OLE1_NATIVE])?, true))
    }

    pub(super) fn preview(&self, id: u32, limit: usize) -> Option<Vec<u8>> {
        let storage = format!("_{id}");
        let index = self.compound.find(&[POOL, &storage, PREVIEW])?;
        let size = usize::try_from(self.compound.size(index)?).ok()?;
        if size > limit {
            return None;
        }
        let metafile = self.compound.read(index, size)?;
        let picture = metafile.get(METAFILE_PICTURE..)?;
        is_metafile(picture).then(|| picture.to_vec())
    }
}

fn is_metafile(picture: &[u8]) -> bool {
    let word = |at: usize| {
        picture
            .get(at..at + 2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
    };
    let placeable = picture.get(..4).is_some_and(|magic| {
        u32::from_le_bytes([magic[0], magic[1], magic[2], magic[3]]) == PLACEABLE
    });
    placeable
        || (matches!(word(0), Some(MEMORY_METAFILE | DISK_METAFILE))
            && word(2) == Some(METAFILE_HEADER_WORDS))
}

#[cfg(test)]
#[path = "objects.test.rs"]
mod tests;
