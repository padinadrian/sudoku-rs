//! Interactive Board
//!
//! Handles helpful actions like automatically clearing notes.

use crate::Board;
use crate::board::to_square_index;
use crate::helpers::{clear_note_for_column, clear_note_for_row, clear_note_for_square};
use crate::number::Number;
use crate::tile::Tile;
use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct InteractiveBoard {
    pub board: Board,
}

impl InteractiveBoard {
    pub fn from_file(path: &PathBuf, lock_values: bool) -> color_eyre::Result<Self> {
        let board = Board::from_file(path, lock_values)?;
        Ok(Self { board })
    }

    pub fn get_tile_mut(&mut self, x: usize, y: usize) -> &mut Tile {
        self.board.get_tile_mut(x, y)
    }

    pub fn is_solved(&self) -> bool {
        self.board.is_solved()
    }

    pub fn set(&mut self, x: usize, y: usize, value: Option<Number>) {
        self.board.set(x, y, value);
        if let Some(number) = value {
            clear_note_for_row(&mut self.board, y, number);
            clear_note_for_column(&mut self.board, x, number);
            clear_note_for_square(&mut self.board, to_square_index(x, y), number);
        }
    }
}
