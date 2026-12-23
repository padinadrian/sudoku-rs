//! cli app

mod ascii_art;
mod cursor;
mod interactive_board;
mod widgets;

use crate::app::widgets::grid::{
    BIG_TILE_HEIGHT, BIG_TILE_WIDTH, SMALL_TILE_HEIGHT, SMALL_TILE_WIDTH,
};
use crate::board::ROW_SIZE;
use crate::number::Number;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use cursor::Cursor;
use interactive_board::InteractiveBoard;
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};
use std::io;
use std::path::PathBuf;
use widgets::grid::Grid;

const MIN_WINDOW_WIDTH: u16 = 56;
const MIN_WINDOW_HEIGHT: u16 = 21;

const TILES_PER_ROW: u16 = ROW_SIZE as u16;

/// Calculate grid width
fn calc_grid_width(small_grid: bool) -> u16 {
    if small_grid {
        TILES_PER_ROW * SMALL_TILE_WIDTH
    } else {
        TILES_PER_ROW * BIG_TILE_WIDTH
    }
}

/// Calculate grid height
fn calc_grid_height(small_grid: bool) -> u16 {
    if small_grid {
        TILES_PER_ROW * SMALL_TILE_HEIGHT
    } else {
        TILES_PER_ROW * BIG_TILE_HEIGHT
    }
}

#[derive(Debug, Default)]
pub struct App {
    /// Holds the state of the sudoku board
    board: InteractiveBoard,
    /// Coordinates of the user's cursor on the board
    cursor: Cursor,
    /// Set to true when the game is solved
    solved: bool,
    /// Set to true when the game should exit
    exit: bool,
    /// True if in note taking mode
    notes_mode: bool,
    /// True if board should be rendered in small mode
    small_grid: bool,
}

impl App {
    /// Start a game from an existing game file.
    pub fn from_file(filename: &PathBuf) -> color_eyre::Result<Self> {
        let board = InteractiveBoard::from_file(filename, true)?;
        let solved = board.is_solved();
        Ok(Self {
            board,
            solved,
            ..Default::default()
        })
    }

    /// Set the small grid flag.
    pub fn small_grid(&mut self, small_grid: bool) {
        self.small_grid = small_grid;
    }

    /// Run the terminal app until it is terminated.
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    /// Render the app in the given window frame.
    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    /// Handle events such as key presses.
    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    /// Handle a key press event.
    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                self.exit()
            }
            KeyCode::Up => {
                if self.cursor.y > 0 {
                    self.cursor.y -= 1;
                }
            }
            KeyCode::Down => {
                if self.cursor.y < 8 {
                    self.cursor.y += 1;
                }
            }
            KeyCode::Left => {
                if self.cursor.x > 0 {
                    self.cursor.x -= 1;
                }
            }
            KeyCode::Right => {
                if self.cursor.x < 8 {
                    self.cursor.x += 1;
                }
            }
            KeyCode::Char('1') => self.handle_number_input(Number::One),
            KeyCode::Char('2') => self.handle_number_input(Number::Two),
            KeyCode::Char('3') => self.handle_number_input(Number::Three),
            KeyCode::Char('4') => self.handle_number_input(Number::Four),
            KeyCode::Char('5') => self.handle_number_input(Number::Five),
            KeyCode::Char('6') => self.handle_number_input(Number::Six),
            KeyCode::Char('7') => self.handle_number_input(Number::Seven),
            KeyCode::Char('8') => self.handle_number_input(Number::Eight),
            KeyCode::Char('9') => self.handle_number_input(Number::Nine),
            KeyCode::Backspace | KeyCode::Delete => self.handle_backspace(),
            KeyCode::Tab => self.toggle_mode(),
            _ => {}
        }
    }

    /// Handle a number input from the board UI.
    fn handle_number_input(&mut self, value: Number) {
        if self.solved {
            return;
        }
        if self.notes_mode {
            self.board
                .get_tile_mut(self.cursor.x, self.cursor.y)
                .toggle_note(value);
        } else {
            self.board.set(self.cursor.x, self.cursor.y, Some(value));
            if self.board.is_solved() {
                self.solved = true;
            }
        }
    }

    /// Handle clearing the currently selected tile.
    fn handle_backspace(&mut self) {
        if self.solved {
            return;
        }
        self.board.set(self.cursor.x, self.cursor.y, None);
        self.board
            .get_tile_mut(self.cursor.x, self.cursor.y)
            .clear_all_notes();
    }

    /// Change between notes and value modes.
    fn toggle_mode(&mut self) {
        self.notes_mode = !self.notes_mode;
    }

    /// Exit the app. Causes the run loop to terminate.
    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Sudoku ".bold());
        let block = if self.solved {
            let solved_text: Line = Line::from(vec![
                " Solved! Press ".into(),
                "<Ctrl-C>".blue().bold(),
                " to Quit ".into(),
            ]);
            Block::bordered()
                .title(title.centered())
                .title_bottom(solved_text.centered())
        } else {
            let instructions = Line::from(vec![
                " Cursor: ".into(),
                "← → ↑ ↓".blue().bold(),
                format!(" ({}, {})", self.cursor.x + 1, self.cursor.y + 1).into(),
                " | Mode: ".into(),
                if self.notes_mode { "Notes" } else { "Value" }.into(),
                " | Quit: ".into(),
                "<Ctrl-C> ".blue().bold(),
            ]);
            Block::bordered()
                .title(title.centered())
                .title_bottom(instructions.centered())
        };

        block.render(area, buf);

        if area.width < MIN_WINDOW_WIDTH || area.height < MIN_WINDOW_HEIGHT {
            let warning_area = area.centered(Constraint::Length(55), Constraint::Length(3));
            let warning_block = Block::bordered().border_set(border::THICK);

            let warning_text = format!(
                "Please resize the window to at least {} by {}.",
                MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT
            );
            Paragraph::new(warning_text.yellow())
                .centered()
                .block(warning_block)
                .render(warning_area, buf);
            return;
        }

        let grid_width = calc_grid_width(self.small_grid);
        let grid_height = calc_grid_height(self.small_grid);

        let grid_area = area.centered(
            Constraint::Length(grid_width),
            Constraint::Length(grid_height + 2),
        );

        let grid_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Length(1),
                Constraint::Length(grid_height),
                Constraint::Length(1),
            ])
            .split(grid_area);

        let grid = Grid::new(
            &self.board.board,
            &self.cursor,
            self.notes_mode,
            self.small_grid,
        );
        grid.render(grid_layout[1], buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_key_event_ctrl_c() {
        let mut app = App::default();
        app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.exit);
    }
}
