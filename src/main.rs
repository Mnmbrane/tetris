use crossterm::{
    self,
    cursor::{Hide, MoveTo},
    event::{Event, KeyCode, KeyEventState, KeyModifiers, poll, read},
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};
use std::{
    io::{Stdout, Write, stdout},
    thread::sleep,
    time::Duration,
};

const HEIGHT: usize = 20;
const WIDTH: usize = 10;

#[derive(Clone, Copy)]
enum Tetrimino {
    None,
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

struct Board {
    grid: [[Tetrimino; WIDTH]; HEIGHT],
}

impl Board {
    fn new() -> Self {
        Self {
            grid: [[Tetrimino::None; WIDTH]; HEIGHT],
        }
    }

    fn get_grid_color(row: usize, col: usize, tetrimino: Tetrimino) -> Color {
        match tetrimino {
            Tetrimino::None => Color::Grey,
            Tetrimino::I => Color::Cyan,
            Tetrimino::O => Color::Yellow,
            Tetrimino::T => Color::DarkMagenta,
            Tetrimino::S => Color::Green,
            Tetrimino::Z => Color::Red,
            Tetrimino::J => Color::Blue,
            Tetrimino::L => Color::Rgb {
                r: 255,
                g: 165,
                b: 0,
            },
        }
    }

    /*
     * Render the board through the terminal... for now
     */
    fn render_board(&self, stdout: &mut Stdout) {
        execute!(stdout, Clear(ClearType::All), MoveTo(0, 0)).unwrap();
        for row in 0..self.grid.len() {
            execute!(stdout, MoveTo(0, row as u16)).unwrap();
            for col in 0..self.grid[row].len() {
                let color = Self::get_grid_color(row, col, self.grid[row][col]);
                queue!(
                    stdout,
                    SetBackgroundColor(color),
                    SetForegroundColor(Color::Black),
                    Print("  "),
                    ResetColor // Reset bg color
                )
                .unwrap()
            }
            //execute!(stdout, Print("\n"));
            queue!(stdout, Print("\n")).unwrap();
        }

        stdout.flush().unwrap();
    }

    fn draw_i_at(&mut self, row: usize, col: usize) {
        self.grid[row][col] = Tetrimino::I;
    }
}

fn main() {
    let mut stdout = stdout();
    let board: Board = Board::new();

    enable_raw_mode().unwrap();
    execute!(stdout, EnterAlternateScreen, Hide).unwrap();

    loop {
        board.render_board(&mut stdout);

        // Poll to see if there is an event,
        // If there is read it
        if poll(Duration::from_secs(0)).unwrap() == true
            && let Event::Key(key) = read().unwrap()
        {
            // Check if ctrl + c to quit out
            if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
                break;
            }
        }
        sleep(Duration::from_millis(33));
    }

    execute!(stdout, LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
}
