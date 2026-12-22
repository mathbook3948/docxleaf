#[cfg(test)]
use std::cell::Cell;

#[cfg(test)]
const KINDS: usize = Work::ZipEntryRead as usize + 1;

#[cfg(test)]
thread_local! {
    static COUNTS: [Cell<usize>; KINDS] = const { [const { Cell::new(0) }; KINDS] };
}

/// Steps of work that tests count to prove a reader stays linear in its input.
#[derive(Clone, Copy)]
pub(crate) enum Work {
    /// A bare URL scanned in the Markdown.
    BareUrl,
    /// A bound value or repeated element visited.
    Binding,
    /// A sector of a compound file read.
    Compound,
    /// A character of a date picture scanned.
    DateScan,
    /// A step of the `.doc` reader.
    Doc,
    /// A cell placed in a table grid.
    Grid,
    /// A byte of MTEF equation data read.
    Mtef,
    /// A relationship looked up by id.
    RelationshipLookup,
    /// A ZIP entry extracted. It stays last, since it sets how many kinds there are.
    ZipEntryRead,
}

impl Work {
    /// Counts `steps` more of this work on the current thread, which only a test build does.
    pub(crate) fn add(self, steps: usize) {
        #[cfg(test)]
        COUNTS.with(|counts| {
            let count = &counts[self as usize];
            count.set(count.get().saturating_add(steps));
        });
        #[cfg(not(test))]
        let _ = steps;
    }

    /// The steps of this work counted on the current thread so far.
    #[cfg(test)]
    pub(crate) fn count(self) -> usize {
        COUNTS.with(|counts| counts[self as usize].get())
    }
}
