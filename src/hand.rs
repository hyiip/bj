#[derive(Clone)]
pub struct Hand {
    pub(crate) cards: Vec<u8>,
}

impl Hand {
    pub fn new() -> Self {
        Hand { cards: Vec::with_capacity(12) }
    }

    pub fn add(&mut self, card: u8) {
        self.cards.push(card);
    }

    /// Returns (total, is_soft). is_soft = at least one Ace counted as 11.
    pub fn total(&self) -> (u8, bool) {
        let mut sum = 0u16;
        let mut aces = 0u16;
        for &c in &self.cards {
            if c == 1 {
                aces += 1;
                sum += 11;
            } else {
                sum += c as u16;
            }
        }
        while sum > 21 && aces > 0 {
            sum -= 10;
            aces -= 1;
        }
        (sum.min(30) as u8, aces > 0)
    }

    pub fn is_blackjack(&self) -> bool {
        self.cards.len() == 2 && self.total().0 == 21
    }

    pub fn is_pair(&self) -> bool {
        self.cards.len() == 2 && self.cards[0] == self.cards[1]
    }
}
