/*
 * This will be the main game struct to initialize and run the game
 * Create a couple things
 * - Game board: Keeps track of different states
 *      - Composition: Tetrimino struct (This is becuase the board should only contain tetriminos)
 * - Bag: Get the next tetriminoes
 * - Score: Keeps track of the scores
 * - Renderer: Using the crossterm api to render onto the terminal
 * -
 */

pub mod bag;
pub mod board;
pub mod renderer;
pub mod score;
pub mod tetrimino;

use std::{io::stdout, time::Duration};

use crossterm::{
    cursor::Hide,
    event::{Event, KeyCode, KeyEvent, KeyModifiers, poll, read},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

use crate::game::{bag::Bag, board::Board, score::Score};

pub struct Game {
    score: Score,
    board: Board,
    bag: Bag,
    game_loop_running: bool,
}

/*
 * 1. Setup the score, board, and bag
 */
impl Game {
    pub fn new() -> Self {
        Self {
            score: Score::new(),
            board: Board::new(),
            bag: Bag::new(),
            game_loop_running: true,
        }
    }

    /*
     * Main game loop
     */
    pub fn run(&mut self) {
        execute!(stdout(), EnterAlternateScreen, Hide).unwrap();

        enable_raw_mode().unwrap();

        while self.game_loop_running {
            // Poll to see if there is an event,
            // If there is read it
            if poll(Duration::from_secs(0)).unwrap() == true
                && let Event::Key(event) = read().unwrap()
            {
                self.handle_key_events(event);
            }
        }

        execute!(stdout(), LeaveAlternateScreen).unwrap();
        disable_raw_mode().unwrap();
    }

    pub fn handle_key_events(&mut self, event: KeyEvent) {
        // Check if ctrl + c to quit out
        if event.code == KeyCode::Char('c') && event.modifiers == KeyModifiers::CONTROL {
            self.game_loop_running = false;
        } else if event.code == KeyCode::Char('i') {
            //board.spawn_tetrimino(Tetrimino::new(TetriminoKind::I));
        }
    }
}
