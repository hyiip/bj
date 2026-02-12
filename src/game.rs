use crate::card::Shoe;
use crate::hand::Hand;
use crate::strategy::{get_action, fallback_for_real_double, Action, Strategy};

#[derive(Clone, Copy, PartialEq)]
pub enum HandType {
    RealMoney,
    Free,
}

pub struct PlayerHand {
    pub hand: Hand,
    pub hand_type: HandType,
    pub is_free_doubled: bool,
    pub is_real_money_doubled: bool,
    pub is_done: bool,
    pub from_split_aces: bool,
}

/// Play dealer hand: hit soft 17, stand hard 17+.
pub fn play_dealer(dealer: &mut Hand, shoe: &mut Shoe) {
    loop {
        let (total, is_soft) = dealer.total();
        if total < 17 || (total == 17 && is_soft) {
            dealer.add(shoe.deal());
        } else {
            break;
        }
    }
}

/// Settle one player hand vs dealer. Returns net P&L in units of original_bet.
///
/// | Hand type  | Double type  | Win | Lose |
/// |------------|-------------|-----|------|
/// | RealMoney  | none        | +1  | -1   |
/// | RealMoney  | free        | +2  | -1   |
/// | RealMoney  | real money  | +2  | -2   |
/// | Free       | none        | +1  |  0   |
/// | Free       | free        | +2  |  0   |
/// | Free       | real money  | +2  | -1   |
pub fn settle_hand(ph: &PlayerHand, dealer_total: u8, dealer_busted: bool) -> f64 {
    let (player_total, _) = ph.hand.total();
    let doubled = ph.is_free_doubled || ph.is_real_money_doubled;
    let win_amount = if doubled { 2.0 } else { 1.0 };
    let lose_amount = match (ph.hand_type, ph.is_real_money_doubled) {
        (HandType::RealMoney, true) => -2.0,
        (HandType::RealMoney, false) => -1.0,
        (HandType::Free, true) => -1.0,
        (HandType::Free, false) => 0.0,
    };

    if player_total > 21 {
        return lose_amount;
    }

    let win = if dealer_busted {
        if dealer_total == 22 {
            return 0.0; // push on dealer 22
        }
        true
    } else if player_total > dealer_total {
        true
    } else if player_total < dealer_total {
        false
    } else {
        return 0.0; // push
    };

    if win { win_amount } else { lose_amount }
}

/// Play a complete round. Returns net P&L as a multiple of the bet.
/// `extra_wager_budget` = how many additional bet-sized units the player can wager
/// for real-money doubles. Pass f64::INFINITY for unlimited, or
/// (bankroll - bet) / bet for gambler's ruin.
pub fn play_round(
    shoe: &mut Shoe,
    rng: &mut impl rand::Rng,
    strat: &Strategy,
    extra_wager_budget: f64,
) -> f64 {
    if shoe.needs_shuffle() {
        shoe.reshuffle(rng);
    }

    let p1 = shoe.deal();
    let d1 = shoe.deal();
    let p2 = shoe.deal();
    let d2 = shoe.deal();

    let mut player_hand = Hand::new();
    player_hand.add(p1);
    player_hand.add(p2);

    let mut dealer_hand = Hand::new();
    dealer_hand.add(d1);
    dealer_hand.add(d2);

    let dealer_up = d1;

    let player_bj = player_hand.is_blackjack();
    let dealer_bj = dealer_hand.is_blackjack();

    if player_bj && dealer_bj { return 0.0; }
    if player_bj { return 1.5; }
    if dealer_bj { return -1.0; }

    let mut hands: Vec<PlayerHand> = vec![PlayerHand {
        hand: player_hand,
        hand_type: HandType::RealMoney,
        is_free_doubled: false,
        is_real_money_doubled: false,
        is_done: false,
        from_split_aces: false,
    }];

    let mut budget = extra_wager_budget;
    let mut i = 0;
    let mut first_action = true;

    while i < hands.len() {
        if hands[i].is_done || hands[i].from_split_aces {
            hands[i].is_done = true;
            i += 1;
            continue;
        }

        let can_surrender = first_action && hands[i].hand.cards.len() == 2 && dealer_up != 1;
        let can_split = hands[i].hand.is_pair() && hands[i].hand.cards.len() == 2 && hands.len() < 4;

        let mut action = get_action(
            &hands[i].hand,
            dealer_up,
            hands[i].hand_type == HandType::Free,
            can_surrender,
            can_split,
            strat,
        );

        // If can't afford real money double, fall back to Hit/Stand
        if action == Action::RealMoneyDouble && budget < 1.0 {
            action = fallback_for_real_double(
                &hands[i].hand,
                dealer_up,
                hands[i].hand_type == HandType::Free,
            );
        }

        first_action = false;

        match action {
            Action::Stand => {
                hands[i].is_done = true;
                i += 1;
            }
            Action::Hit => {
                hands[i].hand.add(shoe.deal());
                let (total, _) = hands[i].hand.total();
                if total >= 21 {
                    hands[i].is_done = true;
                    i += 1;
                }
            }
            Action::FreeDouble => {
                hands[i].hand.add(shoe.deal());
                hands[i].is_free_doubled = true;
                hands[i].is_done = true;
                i += 1;
            }
            Action::RealMoneyDouble => {
                budget -= 1.0;
                hands[i].hand.add(shoe.deal());
                hands[i].is_real_money_doubled = true;
                hands[i].is_done = true;
                i += 1;
            }
            Action::Surrender => {
                return -0.5;
            }
            Action::Split => {
                let split_card = hands[i].hand.cards[1];
                hands[i].hand.cards.pop();
                let is_aces = split_card == 1;

                hands[i].hand.add(shoe.deal());
                if is_aces {
                    hands[i].from_split_aces = true;
                }

                let mut new_hand = Hand::new();
                new_hand.add(split_card);
                new_hand.add(shoe.deal());

                hands.push(PlayerHand {
                    hand: new_hand,
                    hand_type: HandType::Free,
                    is_free_doubled: false,
                    is_real_money_doubled: false,
                    is_done: is_aces,
                    from_split_aces: is_aces,
                });
            }
        }
    }

    let any_alive = hands.iter().any(|h| {
        let (t, _) = h.hand.total();
        t <= 21
    });

    if any_alive {
        play_dealer(&mut dealer_hand, shoe);
    }

    let (dealer_total, _) = dealer_hand.total();
    let dealer_busted = dealer_total > 21;

    let mut net = 0.0;
    for ph in &hands {
        net += settle_hand(ph, dealer_total, dealer_busted);
    }
    net
}
