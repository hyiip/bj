use rand::prelude::*;

pub struct Shoe {
    cards: Vec<u8>, // card values 1-10 (1=Ace, 10=10/J/Q/K)
    pos: usize,
    reshuffle_at: usize,
}

impl Shoe {
    pub fn new(num_decks: u8, penetration: f64, rng: &mut impl Rng) -> Self {
        let mut cards = Vec::with_capacity(num_decks as usize * 52);
        for _ in 0..num_decks {
            for rank in 1u8..=13 {
                let value = if rank >= 10 { 10 } else { rank };
                for _ in 0..4 {
                    cards.push(value);
                }
            }
        }
        let reshuffle_at = (cards.len() as f64 * penetration) as usize;
        cards.shuffle(rng);
        Shoe { cards, pos: 0, reshuffle_at }
    }

    pub fn needs_shuffle(&self) -> bool {
        self.pos >= self.reshuffle_at
    }

    pub fn reshuffle(&mut self, rng: &mut impl Rng) {
        self.cards.shuffle(rng);
        self.pos = 0;
    }

    pub fn deal(&mut self) -> u8 {
        let c = self.cards[self.pos];
        self.pos += 1;
        c
    }
}
