use std::usize;

use crossterm::style::Color;

#[derive(Clone, Copy, Debug)]
pub enum TetriminoKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

#[derive(Clone, Copy, Debug)]
pub enum Orientation {
    Up,
    Right,
    Down,
    Left,
}

pub struct Tetrimino {
    kind: TetriminoKind,
    orientation: Orientation,
}

impl Tetrimino {
    pub fn new(kind: TetriminoKind) -> Self {
        Self {
            kind,
            orientation: Orientation::Up,
        }
    }
    pub fn get_tetrimino_color(&self) -> Color {
        match self.kind {
            TetriminoKind::I => Color::Cyan,
            TetriminoKind::O => Color::Yellow,
            TetriminoKind::T => Color::DarkMagenta,
            TetriminoKind::S => Color::Green,
            TetriminoKind::Z => Color::Red,
            TetriminoKind::J => Color::Blue,
            TetriminoKind::L => Color::Rgb {
                r: 255,
                g: 165,
                b: 0,
            },
        }
    }

    pub fn get_tetrimino_kind(&self) -> TetriminoKind {
        self.kind
    }

    /*
     * Add the absolute and relative coordiantes for a tetris cell
     */
    pub fn get_cell_coordinates_at(&self, at_coord: &(usize, usize)) -> [(usize, usize); 4] {
        use Orientation::*;
        use TetriminoKind::*;

        // lambda function to add the absolute coordinates and relative cell coordinates
        let add_coord_to_cell_coord = |cell_coord: [(usize, usize); 4]| -> [(usize, usize); 4] {
            let row = at_coord.0;
            let col = at_coord.1;
            let mut result_coord = [(0, 0), (0, 0), (0, 0), (0, 0)];

            for (index, &(cell_row, cell_col)) in cell_coord.iter().enumerate() {
                result_coord[index].0 = row + cell_row;
                result_coord[index].1 = col + cell_col;
            }
            result_coord
        };

        // Check the following link
        // https://tetris.wiki/Super_Rotation_System
        match (&self.kind, &self.orientation) {
            (O, Up | Right | Down | Left) => {
                add_coord_to_cell_coord([(0, 1), (0, 2), (1, 1), (1, 2)])
            }

            (I, Up) => add_coord_to_cell_coord([(1, 0), (1, 1), (1, 2), (1, 3)]),
            (I, Right) => add_coord_to_cell_coord([(0, 2), (1, 2), (2, 2), (3, 2)]),
            (I, Down) => add_coord_to_cell_coord([(2, 0), (2, 1), (2, 2), (2, 3)]),
            (I, Left) => add_coord_to_cell_coord([(0, 1), (0, 0), (1, 0), (1, 1)]),

            (T, Up) => add_coord_to_cell_coord([(0, 1), (1, 0), (1, 1), (1, 2)]),
            (T, Right) => add_coord_to_cell_coord([(0, 1), (1, 1), (1, 2), (2, 1)]),
            (T, Down) => add_coord_to_cell_coord([(1, 0), (1, 1), (1, 2), (2, 1)]),
            (T, Left) => add_coord_to_cell_coord([(0, 1), (1, 0), (1, 1), (2, 1)]),

            (S, Up) => add_coord_to_cell_coord([(0, 1), (0, 2), (1, 0), (1, 1)]),
            (S, Right) => add_coord_to_cell_coord([(0, 1), (1, 1), (1, 2), (2, 2)]),
            (S, Down) => add_coord_to_cell_coord([(1, 1), (1, 2), (2, 0), (2, 1)]),
            (S, Left) => add_coord_to_cell_coord([(0, 0), (1, 0), (1, 1), (2, 1)]),

            (Z, Up) => add_coord_to_cell_coord([(0, 0), (0, 1), (1, 1), (1, 2)]),
            (Z, Right) => add_coord_to_cell_coord([(0, 2), (1, 1), (1, 2), (2, 1)]),
            (Z, Down) => add_coord_to_cell_coord([(1, 0), (1, 1), (2, 1), (2, 2)]),
            (Z, Left) => add_coord_to_cell_coord([(0, 1), (1, 0), (1, 1), (2, 0)]),

            (J, Up) => add_coord_to_cell_coord([(0, 0), (1, 0), (1, 1), (1, 2)]),
            (J, Right) => add_coord_to_cell_coord([(0, 1), (0, 2), (1, 1), (2, 1)]),
            (J, Down) => add_coord_to_cell_coord([(1, 0), (1, 1), (1, 2), (2, 2)]),
            (J, Left) => add_coord_to_cell_coord([(0, 1), (1, 1), (2, 0), (2, 1)]),

            (L, Up) => add_coord_to_cell_coord([(0, 2), (1, 0), (1, 1), (1, 2)]),
            (L, Right) => add_coord_to_cell_coord([(0, 1), (1, 1), (2, 1), (2, 2)]),
            (L, Down) => add_coord_to_cell_coord([(1, 0), (1, 1), (1, 2), (2, 0)]),
            (L, Left) => add_coord_to_cell_coord([(0, 0), (0, 1), (1, 1), (2, 1)]),
        }
    }
}
