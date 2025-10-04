use crate::tetrimino;
use crate::tetrimino::Tetrimino;
use crate::tetrimino::TetriminoKind;

use rand::rng;
use rand::seq::SliceRandom;

pub struct Bag {
    tetriminoes: Vec<Tetrimino>,
}

impl Bag {
    pub fn new() -> Self {
        Self {
            tetriminoes: Self::get_rand_tetriminoes(),
        }
    }

    fn get_rand_tetriminoes() -> Vec<Tetrimino> {
        use TetriminoKind::*;
        let mut rand_tet_list = vec![
            Tetrimino::new(I),
            Tetrimino::new(O),
            Tetrimino::new(L),
            Tetrimino::new(J),
            Tetrimino::new(Z),
            Tetrimino::new(S),
            Tetrimino::new(T),
        ];
        rand_tet_list.shuffle(&mut rng());
        rand_tet_list
    }

    fn add_rand_tetriminoes(&mut self) {
        let rand_tet_list = Self::get_rand_tetriminoes();
        self.tetriminoes.extend(rand_tet_list);
    }
}

impl Iterator for Bag {
    type Item = Tetrimino;

    fn next(&mut self) -> Option<Self::Item> {
        self.tetriminoes.pop().or_else(|| {
            self.add_rand_tetriminoes();
            self.tetriminoes.pop()
        })
    }
}

#[cfg(test)]
mod tests {

    // Bring everything from the outer scope into this test module
    use super::*;

    #[test]
    fn test_get_next_rand_tetriminoes() {
        let mut bag = Bag::new();
        bag.add_rand_tetriminoes();
    }
}
