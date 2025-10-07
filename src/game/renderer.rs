use std::io::{Stdout, Write, stdout};

use crossterm::{
    cursor::MoveTo,
    execute, queue,
    style::{Color, Print, SetBackgroundColor},
    terminal::Clear,
};

pub struct Coord {
    row: usize,
    col: usize,
}

pub struct Pixel {
    coord: Coord,
    color: Color,
}

pub struct Renderer {
    stdout: Stdout,
}

impl Renderer {
    pub fn new() -> Self {
        Self { stdout: stdout() }
    }
    pub fn render_pixels(&mut self, pixels: Vec<Pixel>) {
        execute!(self.stdout, Clear(crossterm::terminal::ClearType::All)).unwrap();
        for pixel in pixels {
            queue!(
                self.stdout,
                MoveTo(pixel.coord.col as u16, pixel.coord.row as u16),
                SetBackgroundColor(pixel.color),
                Print("  ")
            );
        }
        self.stdout.flush().unwrap();
    }
}
