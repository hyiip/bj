mod card;
mod game;
mod hand;
mod sim;
mod strategy;

use std::time::Instant;

fn main() {
    let num_decks = 6u8;

    println!("Free Bet Blackjack Simulator (MBS rules)");
    println!("========================================");
    println!(
        "Decks: {}, Dealer hits soft 17, Dealer 22 = push",
        num_decks
    );
    println!("Free double on hard 9-11. Free split on all non-10-value pairs.");
    println!("Strategies: no-x2 (free doubles only) vs with-x2 (real-money soft doubles)");
    println!("Threads: {}\n", rayon::current_num_threads());

    let t0 = Instant::now();

    // Phase 1: Determine correct strategy for soft 18 cells
    let t = Instant::now();
    let (strat_no_x2, strat_with_x2) = sim::run_ev_determination(num_decks);
    println!("(Phase 1: {:.1}s)\n", t.elapsed().as_secs_f64());

    // Phase 2: Per-hand statistics for both strategies
    let t = Instant::now();
    sim::run_variance_analysis(num_decks, &strat_no_x2);
    println!();
    sim::run_variance_analysis(num_decks, &strat_with_x2);
    println!("\n(Phase 2: {:.1}s)\n", t.elapsed().as_secs_f64());

    // Phase 3: Gambler's ruin for both strategies
    let t = Instant::now();
    sim::run_gambler_ruin(num_decks, &strat_no_x2);
    sim::run_gambler_ruin(num_decks, &strat_with_x2);
    println!("(Phase 3: {:.1}s)\n", t.elapsed().as_secs_f64());

    // Strategy comparison
    let t = Instant::now();
    sim::run_strategy_comparison(num_decks, &strat_no_x2, &strat_with_x2);
    println!("(Comparison: {:.1}s)", t.elapsed().as_secs_f64());

    println!("\nTotal: {:.1}s", t0.elapsed().as_secs_f64());
}
