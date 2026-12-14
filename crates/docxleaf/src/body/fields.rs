use super::Piece;
use super::is_listing_field;
use crate::model::TextStyle;

pub(super) struct Field {
    pub(super) instruction: String,
    pub(super) pieces: Vec<Piece>,
    pub(super) form: Option<(String, TextStyle)>,
    in_result: bool,
    listing: bool,
}

#[derive(Default)]
pub(super) struct Fields {
    open: Vec<Field>,
    listing: usize,
    unflushed: usize,
}

impl Fields {
    pub(super) fn begin(&mut self, form: Option<(String, TextStyle)>) {
        self.open.push(Field {
            instruction: String::new(),
            pieces: Vec::new(),
            form,
            in_result: false,
            listing: false,
        });
    }

    pub(super) fn instruction(&mut self) -> Option<Option<&mut String>> {
        let field = self.open.last_mut()?;
        Some((!field.in_result).then_some(&mut field.instruction))
    }

    pub(super) fn separate(&mut self) {
        let Some(field) = self.open.last_mut() else {
            return;
        };
        if !field.in_result && is_listing_field(&field.instruction) {
            field.listing = true;
            self.listing += 1;
        }
        field.in_result = true;
    }

    pub(super) fn end(&mut self) -> Option<Field> {
        let field = self.open.pop()?;
        if field.listing {
            self.listing -= 1;
        }
        self.unflushed = self.unflushed.min(self.open.len());
        Some(field)
    }

    pub(super) fn hold(&mut self, piece: Piece) -> Result<(), Piece> {
        let Some(index) = self.open.len().checked_sub(1) else {
            return Err(piece);
        };
        let field = &mut self.open[index];
        if field.in_result {
            field.pieces.push(piece);
            self.unflushed = self.unflushed.min(index);
        }
        Ok(())
    }

    pub(super) fn flush(&mut self, out: &mut Vec<Piece>) {
        for field in self.open.iter_mut().skip(self.unflushed) {
            #[cfg(test)]
            crate::binding::worked(1);
            out.append(&mut field.pieces);
        }
        self.unflushed = self.open.len();
    }

    pub(super) fn in_listing(&self) -> bool {
        self.listing > 0
    }
}
