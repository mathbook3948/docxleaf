use crate::model::Cell;
use crate::model::Row;
use crate::model::Table;
use crate::xml::Element;
use crate::xml::Ns;

use super::MAX_GRID_COLUMNS;
use super::Reader;
use super::wrapped;

#[derive(Default)]
struct Rows {
    rows: Vec<Row>,
    owners: MergeOwners,
}

#[derive(Default)]
struct MergeOwners {
    columns: Vec<Option<(usize, usize)>>,
}

impl MergeOwners {
    fn start(&mut self, cells: &mut Vec<Cell>, row: usize, column: &mut usize, cell: Cell) {
        let first = *column;
        let width = columns_of(&cell);
        *column = first.saturating_add(width);
        let end = (*column).min(MAX_GRID_COLUMNS);
        if first < end {
            if self.columns.len() < end {
                self.columns.resize(end, None);
            }
            let owner = Some((row, cells.len()));
            if let Some(slots) = self.columns.get_mut(first..end) {
                slots.fill(owner);
            }
        }
        cells.push(cell);
    }

    fn continue_from(&self, rows: &mut [Row], current: usize, column: usize) -> bool {
        let Some(Some((row, index))) = self.columns.get(column) else {
            return false;
        };
        let Some(origin) = rows.get_mut(*row).and_then(|row| row.cells.get_mut(*index)) else {
            return false;
        };
        let reach = usize::try_from(origin.rows)
            .ok()
            .and_then(|rows| row.checked_add(rows));
        if reach != Some(current) {
            return false;
        }
        origin.rows = origin.rows.saturating_add(1);
        true
    }
}

fn columns_of(cell: &Cell) -> usize {
    usize::try_from(cell.columns).unwrap_or(usize::MAX)
}

fn continues_merge(merge: Element<'_>) -> bool {
    !matches!(merge.attribute(Ns::W, "val"), Some("restart"))
}

fn empty_cell(columns: u32) -> Cell {
    Cell {
        blocks: Vec::new(),
        columns,
        rows: 1,
    }
}

impl<'e> Reader<'_, 'e> {
    pub(super) fn table(&mut self, table: Element<'e>) -> Table {
        let style = table
            .child(Ns::W, "tblPr")
            .and_then(|properties| properties.child(Ns::W, "tblStyle"))
            .and_then(|style| style.attribute(Ns::W, "val"))
            .map(str::trim);
        let toggles = self.styles.table_toggles(style);
        self.table_styles.push(toggles);
        let rows = self.table_rows(table);
        self.table_styles.pop();
        Table { rows }
    }

    fn table_rows(&mut self, table: Element<'e>) -> Vec<Row> {
        let mut rows = Rows::default();
        self.collect_rows(table, &mut rows);
        rows.rows
    }

    fn collect_rows(&mut self, parent: Element<'e>, rows: &mut Rows) {
        for element in parent.elements() {
            if element.is(Ns::W, "tr") {
                self.row(element, rows);
            } else if element.is(Ns::W, "sdt") {
                self.control(element, false, |reader, content| {
                    reader.collect_rows(content, rows)
                });
            } else if element.is(Ns::W, "customXml") || element.is(Ns::W, "ins") {
                self.collect_rows(element, rows);
            }
        }
    }

    fn row(&mut self, row: Element<'e>, rows: &mut Rows) {
        let Rows { rows, owners } = rows;
        let properties = row.child(Ns::W, "trPr");
        if properties
            .and_then(|properties| properties.child(Ns::W, "del"))
            .is_some()
        {
            return;
        }
        let grid = |name: &str| {
            properties
                .and_then(|properties| properties.child(Ns::W, name))
                .and_then(|grid| grid.attribute(Ns::W, "val"))
                .and_then(|value| value.trim().parse::<u32>().ok())
                .filter(|columns| *columns > 0)
        };
        let row_index = rows.len();
        let mut cells: Vec<Cell> = Vec::new();
        let mut column = 0usize;
        if let Some(columns) = grid("gridBefore") {
            owners.start(&mut cells, row_index, &mut column, empty_cell(columns));
        }
        for cell in wrapped(row, "tc") {
            let Some((cell, continues)) = self.cell(cell) else {
                continue;
            };
            if continues && owners.continue_from(rows, row_index, column) {
                column = column.saturating_add(columns_of(&cell));
            } else {
                owners.start(&mut cells, row_index, &mut column, cell);
            }
        }
        if let Some(columns) = grid("gridAfter") {
            owners.start(&mut cells, row_index, &mut column, empty_cell(columns));
        }
        rows.push(Row { cells });
    }

    fn cell(&mut self, cell: Element<'e>) -> Option<(Cell, bool)> {
        let (mut across, mut span, mut down) = (None, None, None);
        for property in cell
            .child(Ns::W, "tcPr")
            .into_iter()
            .flat_map(Element::elements)
            .filter(|property| property.ns() == Ns::W)
        {
            let found = match property.name() {
                "hMerge" => &mut across,
                "gridSpan" => &mut span,
                "vMerge" => &mut down,
                _ => continue,
            };
            found.get_or_insert(property);
        }
        if across.is_some_and(continues_merge) {
            return None;
        }
        let columns = span
            .and_then(|span| span.attribute(Ns::W, "val"))
            .and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|columns| *columns > 0)
            .unwrap_or(1);
        let continues = down.is_some_and(continues_merge);
        let blocks = if continues {
            Vec::new()
        } else {
            self.isolated_blocks(self.part, cell)
        };
        Some((
            Cell {
                blocks,
                columns,
                rows: 1,
            },
            continues,
        ))
    }
}

#[cfg(test)]
#[path = "tables.test.rs"]
mod tests;
