//! Features related to minesweeper board generation and manipulation.

pub struct Position {
    x: i128,
    y: i128,
}

impl Position {
    pub fn new(x: i128, y: i128) -> Self {
        Self { x, y }
    }
}

#[derive(Debug)]
pub enum Cell {
    Mine,
    /// Number of adjacent mines (0-8).
    Empty(u8),
}

/// Infinite minesweeper board representation, with a given seed.
pub struct MinesweeperBoardGenerator {
    seed: i128,
}

impl MinesweeperBoardGenerator {
    const MINE_PROBABILITY_DENOMINATOR: u8 = 5;

    pub fn new(seed: i128) -> Self {
        Self { seed }
    }

    /// Cell's content at given position.
    pub fn cell_at(&self, position: &Position) -> Cell {
        if self.is_mine_at(&position) {
            Cell::Mine
        } else {
            let mut neighbors_mine_count = 0;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let neighbor_pos = Position {
                        x: position.x + dx,
                        y: position.y + dy,
                    };
                    if self.is_mine_at(&neighbor_pos) {
                        neighbors_mine_count += 1;
                    }
                }
            }
            Cell::Empty(neighbors_mine_count)
        }
    }

    fn is_mine_at(&self, position: &Position) -> bool {
        let x_mod = (position.x % f64::MAX.trunc() as i128) as f64;
        let y_mod = (position.y % f64::MAX.trunc() as i128) as f64;
        let seed_mod = (self.seed % f64::MAX.trunc() as i128) as f64;

        let x_wave = x_mod.sin();
        let y_wave = y_mod.sin();
        let combined_wave = (x_mod * y_mod * seed_mod).cos();

        let mut trig_value = (x_wave + y_wave + combined_wave).abs().round() as i64;

        if -2 < trig_value && trig_value < 2 {
            trig_value += 5;
        }

        let hash = position.x.wrapping_pow(trig_value as u32)
            .wrapping_add(self.seed)
            .wrapping_pow(2)
            .wrapping_mul(position.y.wrapping_pow(trig_value as u32))
            .wrapping_pow(3)
            ;

        hash % Self::MINE_PROBABILITY_DENOMINATOR as i128 == 0
    }
}
