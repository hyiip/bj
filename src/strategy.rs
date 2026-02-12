use crate::hand::Hand;

pub fn dealer_idx(upcard: u8) -> usize {
    if upcard == 1 { 9 } else { (upcard - 2) as usize }
}

// =============================================================================
// Strategy Tables
// =============================================================================
// Encoded as 2D arrays: [row][dealer_upcard_index]
// 0 = Hit, 1 = Stand, 2 = RealMoneyDouble
// dealer_idx: 2->0, 3->1, ..., 10->8, Ace->9

/// Hard strategy for REAL MONEY hand. Rows: total 5..=21 (index = total - 5).
/// Totals 9-11 handled separately by free double check.
#[rustfmt::skip]
pub const HARD_REAL: [[u8; 10]; 17] = [
    //           2  3  4  5  6  7  8  9 10  A
    /* 5  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 6  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 7  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 8  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 9  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // free double; fallback hit
    /* 10 */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 11 */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 12 */   [0, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    /* 13 */   [0, 1, 1, 1, 1, 0, 0, 0, 0, 0],
    /* 14 */   [1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
    /* 15 */   [1, 1, 1, 1, 1, 0, 0, 0, 0, 0], // surrender vs 10 handled separately
    /* 16 */   [1, 1, 1, 1, 1, 0, 0, 0, 0, 0], // surrender vs 9,10 handled separately
    /* 17 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 18 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 19 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 20 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 21 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Hard strategy for FREE hand (from free split).
#[rustfmt::skip]
pub const HARD_FREE: [[u8; 10]; 17] = [
    //           2  3  4  5  6  7  8  9 10  A
    /* 5  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 6  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 7  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 8  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 9  */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 10 */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 11 */   [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* 12 */   [0, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    /* 13 */   [0, 1, 1, 1, 1, 0, 0, 0, 0, 0],
    /* 14 */   [0, 1, 1, 1, 1, 0, 0, 0, 0, 0], // Hit vs 2 (more aggressive)
    /* 15 */   [1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
    /* 16 */   [1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
    /* 17 */   [1, 1, 1, 1, 1, 0, 0, 0, 1, 0], // Hit vs 7,8,9,A; Stand vs 10
    /* 18 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 19 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 20 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* 21 */   [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Soft strategy for REAL MONEY hand (no real-money doubles).
/// x2 cells replaced: soft 16 vs 6 → H, soft 17 vs 5,6 → H,
/// soft 18 vs 5,6 → default Stand (Phase 1 will verify).
#[rustfmt::skip]
pub const SOFT_REAL: [[u8; 10]; 10] = [
    //              2  3  4  5  6  7  8  9 10  A
    /* soft 12 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 13 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 14 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 15 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 16 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // x2 vs 6 → H
    /* soft 17 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // x2 vs 5,6 → H
    /* soft 18 */ [1, 1, 1, 1, 1, 1, 1, 0, 0, 0], // x2 vs 5,6 → S (default)
    /* soft 19 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* soft 20 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* soft 21 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Soft strategy for FREE hand (no real-money doubles).
#[rustfmt::skip]
pub const SOFT_FREE: [[u8; 10]; 10] = [
    //              2  3  4  5  6  7  8  9 10  A
    /* soft 12 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 13 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 14 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 15 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 16 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 17 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 18 */ [0, 0, 0, 0, 0, 1, 0, 0, 0, 0], // Stand only vs 7
    /* soft 19 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1], // x2 vs 5,6 → S
    /* soft 20 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1], // x2 vs 6 → S
    /* soft 21 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Soft strategy for REAL MONEY hand WITH real-money doubles (x2).
#[rustfmt::skip]
pub const SOFT_REAL_WITH_X2: [[u8; 10]; 10] = [
    //              2  3  4  5  6  7  8  9 10  A
    /* soft 12 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 13 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 14 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 15 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 16 */ [0, 0, 0, 0, 2, 0, 0, 0, 0, 0], // x2 vs 6
    /* soft 17 */ [0, 0, 0, 2, 2, 0, 0, 0, 0, 0], // x2 vs 5,6
    /* soft 18 */ [1, 1, 1, 2, 2, 1, 1, 0, 0, 0], // x2 vs 5,6
    /* soft 19 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* soft 20 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    /* soft 21 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Soft strategy for FREE hand WITH real-money doubles (x2).
#[rustfmt::skip]
pub const SOFT_FREE_WITH_X2: [[u8; 10]; 10] = [
    //              2  3  4  5  6  7  8  9 10  A
    /* soft 12 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 13 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 14 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 15 */ [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    /* soft 16 */ [0, 0, 0, 0, 2, 0, 0, 0, 0, 0], // x2 vs 6
    /* soft 17 */ [0, 0, 0, 2, 2, 0, 0, 0, 0, 0], // x2 vs 5,6
    /* soft 18 */ [0, 0, 2, 2, 2, 1, 0, 0, 0, 0], // x2 vs 4,5,6; Stand vs 7
    /* soft 19 */ [1, 1, 1, 2, 2, 1, 1, 1, 1, 1], // x2 vs 5,6
    /* soft 20 */ [1, 1, 1, 1, 2, 1, 1, 1, 1, 1], // x2 vs 6
    /* soft 21 */ [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Surrender check (real money hand only, dealer not Ace, first action).
pub fn should_surrender(total: u8, is_soft: bool, dealer_up: u8) -> bool {
    if is_soft { return false; }
    let di = dealer_idx(dealer_up);
    match total {
        15 => di == 8,            // vs 10
        16 => di == 7 || di == 8, // vs 9, 10
        _ => false,
    }
}

// =============================================================================
// Action Decision
// =============================================================================

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Hit,
    Stand,
    FreeDouble,
    RealMoneyDouble,
    Split,
    Surrender,
}

/// Runtime strategy: starts from defaults, Phase 1 patches soft 18 cells.
#[derive(Clone)]
pub struct Strategy {
    pub soft_real: [[u8; 10]; 10],
    pub soft_free: [[u8; 10]; 10],
    pub label: &'static str,
}

impl Strategy {
    pub fn default_no_x2() -> Self {
        Strategy {
            soft_real: SOFT_REAL,
            soft_free: SOFT_FREE,
            label: "no-x2",
        }
    }

    pub fn default_with_x2() -> Self {
        Strategy {
            soft_real: SOFT_REAL_WITH_X2,
            soft_free: SOFT_FREE_WITH_X2,
            label: "with-x2",
        }
    }
}

pub fn get_action(
    hand: &Hand,
    dealer_up: u8,
    is_free_hand: bool,
    can_surrender: bool,
    can_split: bool,
    strat: &Strategy,
) -> Action {
    let (total, is_soft) = hand.total();

    if total >= 21 {
        return Action::Stand;
    }

    // Pair splitting (before other decisions)
    if can_split && hand.is_pair() {
        let pair_val = hand.cards[0];
        match pair_val {
            10 => {} // never split 10s (costs real money + breaks 20)
            5 => {}  // don't split 5s (play as hard 10 for free double)
            _ => return Action::Split,
        }
    }

    // Free double on 2-card hard 9, 10, 11
    if hand.cards.len() == 2 && !is_soft {
        let ht = total;
        if (9..=11).contains(&ht) {
            return Action::FreeDouble;
        }
    }

    // Surrender
    if can_surrender && !is_free_hand {
        if should_surrender(total, is_soft, dealer_up) {
            return Action::Surrender;
        }
    }

    // Hit/Stand/RealMoneyDouble lookup
    let di = dealer_idx(dealer_up);
    let action_val = if is_soft {
        let row = (total as usize).saturating_sub(12).min(9);
        if is_free_hand { strat.soft_free[row][di] } else { strat.soft_real[row][di] }
    } else {
        let row = (total as usize).saturating_sub(5).min(16);
        if is_free_hand { HARD_FREE[row][di] } else { HARD_REAL[row][di] }
    };

    match action_val {
        0 => Action::Hit,
        1 => Action::Stand,
        2 => {
            // Real money double only on 2-card hands
            if hand.cards.len() == 2 {
                Action::RealMoneyDouble
            } else {
                // Can't double with 3+ cards, fall back to no-x2 table
                let row = (total as usize).saturating_sub(12).min(9);
                let val = if is_free_hand { SOFT_FREE[row][di] } else { SOFT_REAL[row][di] };
                if val == 0 { Action::Hit } else { Action::Stand }
            }
        }
        _ => unreachable!(),
    }
}

/// Fallback when player can't afford a real money double.
/// Uses the no-x2 soft tables.
pub fn fallback_for_real_double(hand: &Hand, dealer_up: u8, is_free_hand: bool) -> Action {
    let (total, is_soft) = hand.total();
    let di = dealer_idx(dealer_up);
    let val = if is_soft {
        let row = (total as usize).saturating_sub(12).min(9);
        if is_free_hand { SOFT_FREE[row][di] } else { SOFT_REAL[row][di] }
    } else {
        let row = (total as usize).saturating_sub(5).min(16);
        if is_free_hand { HARD_FREE[row][di] } else { HARD_REAL[row][di] }
    };
    if val == 0 { Action::Hit } else { Action::Stand }
}
