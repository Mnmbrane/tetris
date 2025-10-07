/*
 * Keeps track of the score
 */

#[derive(Clone, Copy)]
pub struct Score(u64);

impl Score {
    pub fn new() -> Self {
        Self(0)
    }
}
