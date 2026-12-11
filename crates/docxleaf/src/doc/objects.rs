use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashSet;

use crate::cfb::Compound;
use crate::math;

const POOL: &str = "ObjectPool";
const EQUATION: &str = "Equation Native";

pub(super) struct Objects<'c> {
    compound: &'c Compound<'c>,
    budget: Cell<usize>,
    max_depth: usize,
    shown: RefCell<HashSet<u32>>,
}

impl<'c> Objects<'c> {
    pub(super) fn new(compound: &'c Compound<'c>, budget: usize, max_depth: usize) -> Self {
        Self {
            compound,
            budget: Cell::new(budget),
            max_depth,
            shown: RefCell::new(HashSet::new()),
        }
    }

    pub(super) fn equation(&self, id: u32) -> Option<String> {
        if !self.shown.borrow_mut().insert(id) {
            return None;
        }
        let storage = format!("_{id}");
        let index = self.compound.find(&[POOL, &storage, EQUATION])?;
        let size = usize::try_from(self.compound.size(index)?).ok()?;
        let budget = self.budget.get().checked_sub(size)?;
        self.budget.set(budget);
        let native = self.compound.read(index, size)?;
        math::equation(&native, self.max_depth)
    }
}
