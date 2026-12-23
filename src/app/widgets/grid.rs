//! Grid widget

use crate::app::ascii_art::ASCII_NUMBER_LOOKUP;
use crate::app::cursor::Cursor;
use crate::board::{Board, ROW_SIZE, SquareIndexIter};
use crate::helpers::to_square_index;
use crate::number::Number;
use crate::tile::Tile;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    symbols::{border, merge::MergeStrategy},
    widgets::{Block, Paragraph, Widget},
};

pub const BIG_TILE_WIDTH: u16 = 11;
pub const BIG_TILE_HEIGHT: u16 = 5;

pub const SMALL_TILE_WIDTH: u16 = 6;
pub const SMALL_TILE_HEIGHT: u16 = 3;

/// Return either the char of the given number if the note
/// for that number is set, otherwise return a space char.
fn format_note(tile: &Tile, number: Number) -> char {
    if tile.has_note(number) {
        char::from(number)
    } else {
        ' '
    }
}

/// Get the formatted string grid of which notes are set on
/// this tile.
fn format_notes(tile: &Tile) -> String {
    format!(
        "{} {} {}\n{} {} {}\n{} {} {}",
        format_note(tile, Number::One),
        format_note(tile, Number::Two),
        format_note(tile, Number::Three),
        format_note(tile, Number::Four),
        format_note(tile, Number::Five),
        format_note(tile, Number::Six),
        format_note(tile, Number::Seven),
        format_note(tile, Number::Eight),
        format_note(tile, Number::Nine)
    )
}

pub struct Grid<'a> {
    board: &'a Board,
    cursor: &'a Cursor,
    notes_mode: bool,
    small_grid: bool,
}

impl<'a> Grid<'a> {
    /// Create a new Grid widget
    pub fn new(board: &'a Board, cursor: &'a Cursor, notes_mode: bool, small_grid: bool) -> Self {
        Self {
            board,
            cursor,
            notes_mode,
            small_grid,
        }
    }
}

impl<'a> Widget for &Grid<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let (tile_width, tile_height) = if self.small_grid {
            (SMALL_TILE_WIDTH, SMALL_TILE_HEIGHT)
        } else {
            (BIG_TILE_WIDTH, BIG_TILE_HEIGHT)
        };

        let col_constraints = (0..9).map(|_| Constraint::Length(tile_width));
        let row_constraints = (0..9).map(|_| Constraint::Length(tile_height));
        let horizontal = Layout::horizontal(col_constraints).spacing(-1);
        let vertical = Layout::vertical(row_constraints).spacing(-1);

        let rows = vertical.split(area);
        let cells = rows.iter().flat_map(|row| row.layout_vec(&horizontal));

        let cursor_value = self
            .board
            .get_tile(self.cursor.x, self.cursor.y)
            .get_value();

        for (i, cell) in cells.enumerate() {
            let (row, col) = (i / ROW_SIZE, i % ROW_SIZE);
            let tile = self.board.get_tile(col, row);
            let mut style = Style::new();
            if tile.is_locked() {
                style = style.bold();
            }
            if (row == self.cursor.y) || (col == self.cursor.x) {
                let color = if self.notes_mode {
                    Color::Cyan
                } else {
                    Color::Blue
                };
                style = style.bg(color);
            }
            if cursor_value.is_some() && cursor_value == tile.get_value() {
                let mut mistake = false;
                if (row, col) == (self.cursor.y, self.cursor.x) {
                    for (i, t) in self.board.get_row(row).enumerate() {
                        if i != col && t.get_value() == cursor_value {
                            mistake = true;
                            break;
                        }
                    }
                    for (i, t) in self.board.get_column(col).enumerate() {
                        if i != row && t.get_value() == cursor_value {
                            mistake = true;
                            break;
                        }
                    }
                    let square = to_square_index(col, row);
                    for (x, y) in SquareIndexIter::new(square) {
                        if x != col && y != row && self.board.get_value(x, y) == cursor_value {
                            mistake = true;
                            break;
                        }
                    }
                }
                if mistake {
                    style = style.bg(Color::Red);
                } else {
                    style = style.bg(Color::Green);
                }
            }

            let display_str = if self.small_grid {
                format!("{}", tile)
            } else {
                match tile.get_value() {
                    None => format_notes(tile),
                    Some(value) => String::from(ASCII_NUMBER_LOOKUP[value as usize]),
                }
            };
            Paragraph::new(display_str)
                .block(Block::bordered().merge_borders(MergeStrategy::Exact))
                .centered()
                .style(style)
                .render(cell, buf);
        }

        let col_constraints2 = (0..3).map(|_| Constraint::Length(tile_width * 3 - 2));
        let row_constraints2 = (0..3).map(|_| Constraint::Length(tile_height * 3 - 2));
        let horizontal2 = Layout::horizontal(col_constraints2).spacing(-1);
        let vertical2 = Layout::vertical(row_constraints2).spacing(-1);

        let square_rows = vertical2.split(area);
        let squares = square_rows
            .iter()
            .flat_map(|row| row.layout_vec(&horizontal2));
        for square in squares {
            Paragraph::new("")
                .block(
                    Block::bordered()
                        .border_set(border::THICK)
                        .merge_borders(MergeStrategy::Exact),
                )
                .centered()
                .render(square, buf);
        }
    }
}
