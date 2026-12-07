/// A parsed DOCX file: the blocks of its main body, then its footnotes and endnotes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Document {
    /// The body in reading order.
    pub blocks: Vec<Block>,
    /// The footnotes and endnotes that the body refers to, in the order of their first reference.
    pub notes: Vec<Note>,
}

impl Document {
    /// Renders the document as CommonMark with GitHub tables and footnotes.
    pub fn to_markdown(&self) -> String {
        crate::markdown::render(self)
    }
}

/// A block of the body, a table cell, or a note.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Block {
    /// A paragraph, heading, or list item.
    Paragraph(Paragraph),
    /// A table.
    Table(Table),
    /// The start of a new page, where the file records one: a page or section break, or a page
    /// boundary that the program which last saved the file laid out.
    PageBreak,
}

/// A paragraph and the role its style or numbering gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Paragraph {
    /// What the paragraph is.
    pub role: Role,
    /// Its content.
    pub inlines: Vec<Inline>,
}

/// What a paragraph is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Role {
    /// Body text.
    Body,
    /// The document's title, from the `Title` style.
    Title,
    /// A heading of level 1 to 6, from `Heading 1` down.
    Heading(u8),
    /// An item of a list, at a depth that counts from 0.
    ListItem {
        /// The nesting depth, 0 for the outermost list.
        depth: u8,
        /// The marker before the item.
        marker: Marker,
    },
}

/// The marker that Word shows before a list item.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Marker {
    /// A bullet.
    Bullet,
    /// A plain decimal number followed by a period, such as `3.`.
    Number(u32),
    /// Any other label, as Word shows it, such as `(a)`, `iv.`, or `1.2.`.
    Label(String),
}

/// A table, row by row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Table {
    /// The rows from the top.
    pub rows: Vec<Row>,
}

/// A table row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Row {
    /// The cells that start in this row, in grid order from the left. A grid slot that a cell
    /// from a row above covers through [`Cell::rows`] has no cell in this row.
    pub cells: Vec<Cell>,
}

/// A table cell.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cell {
    /// The content, shown in every grid slot the cell covers.
    pub blocks: Vec<Block>,
    /// The grid columns the cell spans from its own first slot, at least 1, like HTML `colspan`.
    pub columns: u32,
    /// The rows the cell spans from the row that holds it, at least 1, like HTML `rowspan`. A
    /// cell that continues a vertical merge is not in [`Row::cells`]: the cell that starts the
    /// merge counts it here.
    pub rows: u32,
}

/// Inline content of a paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Inline {
    /// A run of text in one style.
    Text {
        /// The text.
        text: String,
        /// Its emphasis.
        style: TextStyle,
    },
    /// A hyperlink to a URL or, for a target that starts with `#`, a bookmark.
    Link {
        /// The target.
        target: String,
        /// The linked content.
        inlines: Vec<Inline>,
    },
    /// A line break inside the paragraph.
    LineBreak,
    /// A reference to the note at this index of [`Document::notes`].
    NoteRef(usize),
    /// A picture, chart, or shape, by its alternative text.
    Image {
        /// The alternative text the author gave it, or its title when it has none, or empty.
        alt: String,
        /// The image's part name in the package, such as `word/media/image1.png`, or its URL when
        /// the file links to an external picture. `None` for a chart or shape with no picture.
        target: Option<String>,
    },
}

/// The emphasis of a run of text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextStyle {
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Struck through.
    pub strike: bool,
}

/// A footnote or endnote.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Note {
    /// Footnote or endnote.
    pub kind: NoteKind,
    /// Its content.
    pub blocks: Vec<Block>,
}

/// Which kind of note a [`Note`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NoteKind {
    /// A note at the foot of a page.
    Footnote,
    /// A note at the end of the document or section.
    Endnote,
}
