mod bag;
mod tetrimino;

use crossterm::{
    self,
    cursor::{Hide, MoveTo},
    event::{Event, KeyCode, KeyModifiers, poll, read},
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor},
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};

use std::{
    io::{Stdout, Write, stdout},
    time::{Duration, Instant},
};

use crate::{
    bag::Bag,
    tetrimino::{Coord, Tetrimino, TetriminoKind},
};

type Cell = Color;

const HEIGHT: usize = 20;
const WIDTH: usize = 10;

const DEFAULT_COLOR: Cell = Cell::Grey;
const SPAWN_COORD: Coord = (0, 0);

enum PieceState {
    Spawn,
    Falling,
    Landed,
}

struct Board {
    board: [[Cell; WIDTH]; HEIGHT],
    falling_rate: f32, // block per second
    piece_state: PieceState,
    coord: Coord,
    last_update: Instant,
    stdout: Stdout,

    bag: Bag,
    get_curr_tetrimino: Option<Tetrimino>,
    get_next_tetrimino: Option<Tetrimino>,
}

impl Board {
    fn new() -> Self {
        Self {
            board: [[DEFAULT_COLOR; WIDTH]; HEIGHT],
            falling_rate: 1.0, // 1 block per second
            piece_state: PieceState::Spawn,
            coord: SPAWN_COORD,
            last_update: Instant::now(),
            stdout: stdout(),
            bag: Bag::new(),
            get_curr_tetrimino: None,
            get_next_tetrimino: None,
        }
    }
    /*
     * Render the board through the terminal... for now
     */
    fn render_board(&mut self) {
        execute!(self.stdout, Clear(crossterm::terminal::ClearType::All)).unwrap();
        for row in 0..self.board.len() {
            execute!(self.stdout, MoveTo(0, row as u16)).unwrap();
            for col in 0..self.board[row].len() {
                queue!(
                    self.stdout,
                    SetBackgroundColor(self.board[row][col]),
                    Print("  "),
                    ResetColor // Reset bg color
                )
                .unwrap()
            }
            //execute!(stdout, Print("\n"));
            queue!(self.stdout, Print("\n")).unwrap();
        }

        self.stdout.flush().unwrap();
    }

    // Add a tetrimino piece based on it's coordinates
    fn render_curr_tetrimino(&mut self) {
        let cell_coords = self
            .get_curr_tetrimino
            .unwrap()
            .get_cell_coordinates_at(&self.coord);

        for (row, col) in cell_coords {
            self.board[row][col] = self.get_curr_tetrimino.unwrap().get_tetrimino_color();
            queue!(
                self.stdout,
                MoveTo((col * 2) as u16, row as u16),
                SetBackgroundColor(self.board[row][col]),
                Print("  "),
                ResetColor // Reset bg color
            )
            .unwrap()
        }
        self.stdout.flush().unwrap();
    }

    fn derender_curr_tetrimino(&mut self) {
        for (row, col) in self
            .get_curr_tetrimino
            .unwrap()
            .get_cell_coordinates_at(&self.coord)
        {
            self.board[row][col] = DEFAULT_COLOR;
            queue!(
                self.stdout,
                MoveTo((col * 2) as u16, row as u16),
                SetBackgroundColor(DEFAULT_COLOR),
                Print("  "),
                ResetColor // Reset bg color
            )
            .unwrap()
        }
        self.stdout.flush().unwrap();
    }

    fn update_tetrimino(&mut self) {
        use PieceState::*;
        match self.piece_state {
            Spawn => {
                self.get_curr_tetrimino = self.get_next_tetrimino.or_else(|| {
                    self.get_next_tetrimino = self.bag.next();
                    self.bag.next()
                });
                self.render_curr_tetrimino();
                self.piece_state = PieceState::Falling;
            }
            Falling => {
                // Despawn the tetrimino
                self.derender_curr_tetrimino();

                // update coordinate decrementing the row
                self.coord.0 += 1;

                self.render_curr_tetrimino();

                // hits the bottom of the board or hits another piece
            }
            Landed => {
                // wait 500 ms before locking
            }
        }
        // check if none, if none then spawn
        // apply downward movement
    }
}

fn main() {
    execute!(stdout(), EnterAlternateScreen, Hide).unwrap();
    let mut board: Board = Board::new();

    enable_raw_mode().unwrap();

    // spawn tetrimino
    board.render_board();

    loop {
        // Poll to see if there is an event,
        // If there is read it
        if poll(Duration::from_secs(0)).unwrap() == true
            && let Event::Key(key) = read().unwrap()
        {
            // Check if ctrl + c to quit out
            if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
                break;
            } else if key.code == KeyCode::Char('i') {
                //board.spawn_tetrimino(Tetrimino::new(TetriminoKind::I));
            }
        }

        if board.last_update.elapsed() > Duration::from_secs_f32(1.0 / board.falling_rate) {
            board.update_tetrimino();
            board.last_update = Instant::now();
        }
    }

    execute!(stdout(), LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
}
