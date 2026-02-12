use crate::card::Shoe;
use crate::game::{play_dealer, play_round};
use crate::hand::Hand;
use crate::strategy::{
    dealer_idx, Action, Strategy, HARD_FREE, HARD_REAL, SOFT_FREE, SOFT_REAL,
};
use rand::prelude::*;
use rand::rngs::SmallRng;
use rayon::prelude::*;

// =============================================================================
// Phase 1: EV Determination for Soft 18
// =============================================================================

/// Simulate EV for soft 18 with forced first action. Returns (sum_pnl, count).
fn ev_soft18_chunk(
    dealer_up_target: u8,
    force_action: Action,
    is_free_hand: bool,
    num_trials: u64,
    num_decks: u8,
    seed: u64,
) -> (f64, u64) {
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut shoe = Shoe::new(num_decks, 0.75, &mut rng);
    let mut total_pnl = 0.0;

    let soft_table = if is_free_hand { &SOFT_FREE } else { &SOFT_REAL };
    let hard_table = if is_free_hand { &HARD_FREE } else { &HARD_REAL };

    for _ in 0..num_trials {
        if shoe.needs_shuffle() {
            shoe.reshuffle(&mut rng);
        }

        let mut player_hand = Hand::new();
        player_hand.add(1); // Ace
        player_hand.add(7); // soft 18

        let d2 = shoe.deal();
        let mut dealer_hand = Hand::new();
        dealer_hand.add(dealer_up_target);
        dealer_hand.add(d2);

        if dealer_hand.is_blackjack() {
            if !is_free_hand {
                total_pnl -= 1.0;
            }
            continue;
        }

        match force_action {
            Action::Stand => {}
            Action::Hit => {
                player_hand.add(shoe.deal());
                let (total, _) = player_hand.total();
                if total < 21 {
                    loop {
                        let (t, s) = player_hand.total();
                        if t >= 21 {
                            break;
                        }
                        let di = dealer_idx(dealer_up_target);
                        let act = if s {
                            let row = (t as usize).saturating_sub(12).min(9);
                            soft_table[row][di]
                        } else {
                            let row = (t as usize).saturating_sub(5).min(16);
                            hard_table[row][di]
                        };
                        if act == 1 {
                            break;
                        }
                        player_hand.add(shoe.deal());
                    }
                }
            }
            _ => unreachable!(),
        }

        let (player_total, _) = player_hand.total();
        if player_total > 21 {
            if !is_free_hand {
                total_pnl -= 1.0;
            }
            continue;
        }

        play_dealer(&mut dealer_hand, &mut shoe);
        let (dealer_total, _) = dealer_hand.total();

        if dealer_total > 21 {
            if dealer_total != 22 {
                total_pnl += 1.0;
            }
        } else if player_total > dealer_total {
            total_pnl += 1.0;
        } else if player_total < dealer_total {
            if !is_free_hand {
                total_pnl -= 1.0;
            }
        }
    }

    (total_pnl, num_trials)
}

/// Runs Phase 1: determines optimal soft 18 actions, returns (no-x2, with-x2) strategies.
pub fn run_ev_determination(num_decks: u8) -> (Strategy, Strategy) {
    println!("=== Phase 1: EV for Soft 18 (no real-money double) ===");
    println!("Testing Hit vs Stand for soft 18 vs dealer 5 and 6");
    println!("(6-deck, dealer hits soft 17, 22 = push)\n");

    let total_trials = 20_000_000u64;
    let num_chunks = rayon::current_num_threads() as u64;
    let chunk_size = total_trials / num_chunks;

    let mut strat_no_x2 = Strategy::default_no_x2();

    for dealer_up in [5u8, 6] {
        let ev_stand: f64 = (0..num_chunks)
            .into_par_iter()
            .map(|i| {
                let (sum, _) = ev_soft18_chunk(
                    dealer_up,
                    Action::Stand,
                    false,
                    chunk_size,
                    num_decks,
                    i * 1000 + 1,
                );
                sum
            })
            .sum::<f64>()
            / total_trials as f64;

        let ev_hit: f64 = (0..num_chunks)
            .into_par_iter()
            .map(|i| {
                let (sum, _) = ev_soft18_chunk(
                    dealer_up,
                    Action::Hit,
                    false,
                    chunk_size,
                    num_decks,
                    i * 1000 + 500,
                );
                sum
            })
            .sum::<f64>()
            / total_trials as f64;

        let better = if ev_hit > ev_stand { "HIT" } else { "STAND" };
        let diff = (ev_hit - ev_stand).abs();
        println!(
            "Soft 18 vs Dealer {}: Stand EV = {:+.5}, Hit EV = {:+.5} → {} (delta={:.5})",
            dealer_up, ev_stand, ev_hit, better, diff
        );

        let di = dealer_idx(dealer_up);
        strat_no_x2.soft_real[6][di] = if ev_hit > ev_stand { 0 } else { 1 };
    }

    println!("\nFinalized soft 18 row (real money):");
    let labels = ["2", "3", "4", "5", "6", "7", "8", "9", "10", "A"];
    for (j, &v) in strat_no_x2.soft_real[6].iter().enumerate() {
        print!("  vs {}: {}", labels[j], if v == 0 { "H" } else { "S" });
    }
    println!();

    // Free hand (informational only)
    println!("\n(Free hand soft 18 vs 2-6 for reference:)");
    for dealer_up in 2u8..=6 {
        let ev_stand: f64 = (0..num_chunks)
            .into_par_iter()
            .map(|i| {
                let (sum, _) = ev_soft18_chunk(
                    dealer_up,
                    Action::Stand,
                    true,
                    chunk_size,
                    num_decks,
                    i * 1000 + 2000,
                );
                sum
            })
            .sum::<f64>()
            / total_trials as f64;

        let ev_hit: f64 = (0..num_chunks)
            .into_par_iter()
            .map(|i| {
                let (sum, _) = ev_soft18_chunk(
                    dealer_up,
                    Action::Hit,
                    true,
                    chunk_size,
                    num_decks,
                    i * 1000 + 3000,
                );
                sum
            })
            .sum::<f64>()
            / total_trials as f64;

        let better = if ev_hit > ev_stand { "HIT" } else { "STAND" };
        println!(
            "  Free soft 18 vs Dealer {}: Stand EV = {:+.5}, Hit EV = {:+.5} → {}",
            dealer_up, ev_stand, ev_hit, better
        );
    }
    println!();

    let strat_with_x2 = Strategy::default_with_x2();
    println!("With-x2 strategy: soft doubles use real-money double tables (fixed).");
    println!();

    (strat_no_x2, strat_with_x2)
}

// =============================================================================
// Phase 2: Per-hand EV and Variance
// =============================================================================

struct HandStats {
    sum: f64,
    sum_sq: f64,
    outcomes: [u64; 5],
    count: u64,
}

fn hand_stats_chunk(num_rounds: u64, num_decks: u8, seed: u64, strat: &Strategy) -> HandStats {
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut shoe = Shoe::new(num_decks, 0.75, &mut rng);
    let mut stats = HandStats {
        sum: 0.0,
        sum_sq: 0.0,
        outcomes: [0; 5],
        count: num_rounds,
    };

    for _ in 0..num_rounds {
        let pnl = play_round(&mut shoe, &mut rng, strat, f64::INFINITY);
        stats.sum += pnl;
        stats.sum_sq += pnl * pnl;
        let idx = if pnl < -1.01 {
            0
        } else if pnl < -0.01 {
            1
        } else if pnl.abs() < 0.01 {
            2
        } else if pnl < 1.49 {
            3
        } else {
            4
        };
        stats.outcomes[idx] += 1;
    }
    stats
}

pub fn run_variance_analysis(num_decks: u8, strat: &Strategy) {
    println!("=== Per-hand EV and Variance ({}) ===\n", strat.label);

    let total_rounds = 10_000_000u64;
    let num_chunks = rayon::current_num_threads() as u64;
    let chunk_size = total_rounds / num_chunks;

    let results: Vec<HandStats> = (0..num_chunks)
        .into_par_iter()
        .map(|i| hand_stats_chunk(chunk_size, num_decks, i * 7919 + 42, strat))
        .collect();

    let mut sum = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut outcomes = [0u64; 5];
    let mut n = 0u64;
    for r in &results {
        sum += r.sum;
        sum_sq += r.sum_sq;
        for j in 0..5 {
            outcomes[j] += r.outcomes[j];
        }
        n += r.count;
    }

    let mean = sum / n as f64;
    let var = sum_sq / n as f64 - mean * mean;
    let std = var.sqrt();

    println!("Hands simulated:  {}", n);
    println!(
        "Mean P&L per hand: {:+.5} (house edge: {:.3}%)",
        mean,
        -mean * 100.0
    );
    println!("Std dev per hand:  {:.4}", std);
    println!("Variance per hand: {:.4}", var);
    println!();
    println!("Outcome distribution:");
    println!(
        "  Big loss (<-1):  {:>5.2}%",
        outcomes[0] as f64 / n as f64 * 100.0
    );
    println!(
        "  Loss (-1):       {:>5.2}%",
        outcomes[1] as f64 / n as f64 * 100.0
    );
    println!(
        "  Push (0):        {:>5.2}%",
        outcomes[2] as f64 / n as f64 * 100.0
    );
    println!(
        "  Win (+1):        {:>5.2}%",
        outcomes[3] as f64 / n as f64 * 100.0
    );
    println!(
        "  Big win (>+1):   {:>5.2}%",
        outcomes[4] as f64 / n as f64 * 100.0
    );
}

// =============================================================================
// Phase 3: Gambler's Ruin with Anti-Martingale
// =============================================================================

struct RuinResult {
    win_rate: f64,
    avg_hands: f64,
    std_hands: f64,
    avg_pnl: f64,
}

struct RuinChunkResult {
    wins: u64,
    total_hands: u64,
    total_hands_sq: f64,
    total_pnl: f64,
    sessions: u64,
}

fn gambler_ruin_chunk(
    p_start: f64,
    p_upper: f64,
    step_k: u32,
    num_sessions: u64,
    num_decks: u8,
    seed: u64,
    strat: &Strategy,
) -> RuinChunkResult {
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut shoe = Shoe::new(num_decks, 0.75, &mut rng);

    let mut res = RuinChunkResult {
        wins: 0,
        total_hands: 0,
        total_hands_sq: 0.0,
        total_pnl: 0.0,
        sessions: num_sessions,
    };

    for _ in 0..num_sessions {
        let mut bankroll = p_start;
        let mut level: u32 = 0;
        let mut hands_played: u64 = 0;

        loop {
            // Drop to affordable level if needed
            if (1u64 << level) as f64 > bankroll {
                level = 0;
                while level + 1 < step_k && (1u64 << (level + 1)) as f64 <= bankroll {
                    level += 1;
                }
                if (1u64 << level) as f64 > bankroll {
                    break; // ruin: can't even afford 1b
                }
            }
            let bet = (1u64 << level) as f64;
            let extra_budget = (bankroll - bet) / bet;

            let pnl_ratio = play_round(&mut shoe, &mut rng, strat, extra_budget);
            let pnl = pnl_ratio * bet;
            bankroll += pnl;
            hands_played += 1;

            if pnl > 0.0 {
                level += 1;
                if level >= step_k {
                    level = 0;
                }
            } else if pnl < 0.0 {
                level = 0;
            }

            if bankroll <= 0.0 {
                break;
            }
            if bankroll >= p_upper {
                res.wins += 1;
                break;
            }
        }

        res.total_pnl += bankroll - p_start;
        res.total_hands += hands_played;
        res.total_hands_sq += (hands_played as f64).powi(2);
    }
    res
}

fn gambler_ruin_sim(
    p_start: f64,
    p_upper: f64,
    step_k: u32,
    num_sessions: u64,
    num_decks: u8,
    strat: &Strategy,
) -> RuinResult {
    let num_chunks = rayon::current_num_threads() as u64;
    let chunk_size = num_sessions / num_chunks;

    let results: Vec<RuinChunkResult> = (0..num_chunks)
        .into_par_iter()
        .map(|i| {
            let seed = i * 13337
                + (step_k as u64) * 997
                + ((p_upper * 10.0) as u64) * 31
                + ((p_start * 10.0) as u64) * 7;
            gambler_ruin_chunk(p_start, p_upper, step_k, chunk_size, num_decks, seed, strat)
        })
        .collect();

    let mut wins = 0u64;
    let mut total_hands = 0u64;
    let mut total_hands_sq = 0.0f64;
    let mut total_pnl = 0.0f64;
    let mut n = 0u64;
    for r in &results {
        wins += r.wins;
        total_hands += r.total_hands;
        total_hands_sq += r.total_hands_sq;
        total_pnl += r.total_pnl;
        n += r.sessions;
    }

    let nf = n as f64;
    let avg_hands = total_hands as f64 / nf;
    let var_hands = total_hands_sq / nf - avg_hands.powi(2);

    RuinResult {
        win_rate: wins as f64 / nf,
        avg_hands,
        std_hands: var_hands.max(0.0).sqrt(),
        avg_pnl: total_pnl / nf,
    }
}

pub fn run_gambler_ruin(num_decks: u8, strat: &Strategy) {
    println!(
        "=== Phase 3: Gambler's Ruin with Anti-Martingale ({}) ===\n",
        strat.label
    );

    let sessions = 500_000u64;
    let p_starts = [10.0f64, 20.0, 40.0];
    let target_ratios = [1.25, 1.5, 2.0, 3.0, 4.0];
    let step_sizes: Vec<u32> = vec![1, 2, 3, 4, 5];
    let detailed_ratios = [1.1, 1.2, 1.3, 1.4, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0];

    println!("Sessions per config: {}\n", sessions);

    for &p_start in &p_starts {
        println!("--- P = {} units ---\n", p_start);

        // Main grid
        print!("{:<8}", "P_U");
        for &k in &step_sizes {
            print!(" | k={}: WR%    E[H]    σ[H]  E[PnL]", k);
        }
        println!();
        println!("{}", "-".repeat(8 + step_sizes.len() * 38));

        let upper_targets: Vec<f64> = target_ratios.iter().map(|&r| p_start * r).collect();

        for &p_upper in &upper_targets {
            print!("{:<8.1}", p_upper);
            for &k in &step_sizes {
                let r = gambler_ruin_sim(p_start, p_upper, k, sessions, num_decks, strat);
                print!(
                    " | {:>5.1}% {:>7.0} {:>7.0} {:>+7.2}",
                    r.win_rate * 100.0,
                    r.avg_hands,
                    r.std_hands,
                    r.avg_pnl,
                );
            }
            println!();
        }

        // Detailed k=3 sweep
        println!("\n  Detailed: Step size k=3 (b -> 2b -> 4b -> reset)\n");
        println!(
            "  {:<8} {:>8} {:>8} {:>8} {:>10} {:>6}",
            "P_U", "WR%", "E[H]", "σ[H]", "E[PnL]", "P_U/P"
        );
        println!("  {}", "-".repeat(54));

        let detailed_targets: Vec<f64> =
            detailed_ratios.iter().map(|&r| p_start * r).collect();

        for &p_upper in &detailed_targets {
            let r = gambler_ruin_sim(p_start, p_upper, 3, sessions, num_decks, strat);
            println!(
                "  {:<8.1} {:>7.2}% {:>8.0} {:>8.0} {:>+10.3} {:>6.1}x",
                p_upper,
                r.win_rate * 100.0,
                r.avg_hands,
                r.std_hands,
                r.avg_pnl,
                p_upper / p_start,
            );
        }

        // Flat bet vs AM2 vs AM3 comparison
        println!("\n  Flat bet (k=1) vs Anti-Martingale (k=2, k=3)\n");
        println!(
            "  {:<8} {:>9} {:>9} {:>9} {:>9} {:>9} {:>9}",
            "P_U", "Flat WR%", "AM2 WR%", "AM3 WR%", "Flat E[H]", "AM2 E[H]", "AM3 E[H]"
        );
        println!("  {}", "-".repeat(62));

        for &p_upper in &upper_targets {
            let flat = gambler_ruin_sim(p_start, p_upper, 1, sessions, num_decks, strat);
            let am2 = gambler_ruin_sim(p_start, p_upper, 2, sessions, num_decks, strat);
            let am3 = gambler_ruin_sim(p_start, p_upper, 3, sessions, num_decks, strat);
            println!(
                "  {:<8.1} {:>8.2}% {:>8.2}% {:>8.2}% {:>9.0} {:>9.0} {:>9.0}",
                p_upper,
                flat.win_rate * 100.0,
                am2.win_rate * 100.0,
                am3.win_rate * 100.0,
                flat.avg_hands,
                am2.avg_hands,
                am3.avg_hands,
            );
        }

        println!();
    }
}

// =============================================================================
// Strategy Comparison
// =============================================================================

pub fn run_strategy_comparison(num_decks: u8, strat_no_x2: &Strategy, strat_with_x2: &Strategy) {
    println!("=== Strategy Comparison: no-x2 vs with-x2 (k=3) ===\n");

    let sessions = 500_000u64;
    let p_starts = [10.0f64, 20.0, 40.0];
    let ratios = [1.25, 1.5, 2.0, 3.0, 4.0];

    println!("Sessions per config: {}\n", sessions);

    for &p_start in &p_starts {
        println!("--- P = {} units ---\n", p_start);
        println!(
            "  {:<8} {:>10} {:>10} {:>8}",
            "P_U", "no-x2 WR%", "x2 WR%", "delta"
        );
        println!("  {}", "-".repeat(40));

        for &ratio in &ratios {
            let p_upper = p_start * ratio;
            let r1 = gambler_ruin_sim(p_start, p_upper, 3, sessions, num_decks, strat_no_x2);
            let r2 = gambler_ruin_sim(p_start, p_upper, 3, sessions, num_decks, strat_with_x2);
            let delta = r2.win_rate - r1.win_rate;
            println!(
                "  {:<8.1} {:>9.2}% {:>9.2}% {:>+7.2}%",
                p_upper,
                r1.win_rate * 100.0,
                r2.win_rate * 100.0,
                delta * 100.0,
            );
        }
        println!();
    }
}
