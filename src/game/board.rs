use crate::game::tetrimino::{Tetrimino, TetriminoKind};

const HEIGHT: usize = 20;
const WIDTH: usize = 10;

const SPAWN_COORD: (usize, usize) = (0, 0);

#[derive(Clone, Copy, PartialEq)]
enum BoardState {
    Start,
    Spawning,
    Falling,
    Landing,
    Landed,
    Paused,
}

pub struct Board {
    board: [[Option<TetriminoKind>; WIDTH]; HEIGHT], // can be any tetrimino kind or None
    state: BoardState,
    current_tetrimino: Option<Tetrimino>,
}

impl Board {
    pub fn new() -> Self {
        Self {
            board: [[None; WIDTH]; HEIGHT],
            state: BoardState::Start,
            current_tetrimino: None,
        }
    }

    pub fn spawn(&mut self, tetrimino: Tetrimino) {
        if self.state != BoardState::Start {
            panic!("Tried to spawn but state wasn't Start!");
        }

        match tetrimino.get_tetrimino_kind() {
            TetriminoKind::I => self.current_tetrimino = Some(tetrimino),
            TetriminoKind::O => self.current_tetrimino = Some(tetrimino),
            TetriminoKind::T => self.current_tetrimino = Some(tetrimino),
            TetriminoKind::S => self.current_tetrimino = Some(tetrimino),
            TetriminoKind::Z => self.current_tetrimino = Some(tetrimino),
            TetriminoKind::J => self.current_tetrimino = Some(tetrimino),
            TetriminoKind::L => self.current_tetrimino = Some(tetrimino),
        }
    }
}
