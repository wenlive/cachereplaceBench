use cache_replacement_bench::cache::{Algorithm, Cache};
use cache_replacement_bench::patterns::{self, Pattern};
use cache_replacement_bench::stats::{self, BenchResult};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    // --- parse CLI ------------------------------------------------------
    let mut alg_filter: Option<String> = None;
    let mut capacity: usize = 100;
    let mut list_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-a" | "--algorithm" => {
                i += 1;
                if i < args.len() {
                    alg_filter = Some(args[i].clone());
                }
            }
            "-c" | "--capacity" => {
                i += 1;
                if i < args.len() {
                    capacity = args[i].parse().expect("invalid capacity");
                }
            }
            "-l" | "--list" => list_mode = true,
            "-h" | "--help" => {
                print_help();
                return;
            }
            other => {
                eprintln!("unknown flag: {other}");
                print_help();
                return;
            }
        }
        i += 1;
    }

    if list_mode {
        println!("Algorithms:  clock  arc  lirs  2q  (or \"all\")");
        println!("Patterns:    sequential  uniform  zipfian  hotcold");
        return;
    }

    // --- build algorithm set ---------------------------------------------
    let algorithms: Vec<Algorithm> = match alg_filter.as_deref() {
        None | Some("all") => Algorithm::all(capacity),
        Some(name) => vec![Algorithm::new(name, capacity)],
    };

    // --- build pattern set -----------------------------------------------
    let patterns: Vec<Pattern> = patterns::standard_patterns();

    // --- run benchmarks --------------------------------------------------
    println!(
        "Cache Replacement Benchmark  |  capacity = {capacity}  |  {} algorithm(s)  |  {} pattern(s)\n",
        algorithms.len(),
        patterns.len()
    );

    let mut results: Vec<BenchResult> = Vec::new();

    for mut alg in algorithms {
        let alg_name = alg.name().to_string();
        for pat in &patterns {
            // Reset stats and warm cache by replaying the trace.
            alg.reset_stats();
            for &page in &pat.pages {
                alg.access(page);
            }

            results.push(BenchResult::new(
                &alg_name,
                &pat.name,
                capacity,
                pat.pages.len() as u64,
                alg.hit_count(),
                alg.miss_count(),
            ));
        }
    }

    stats::print_table(&results);
}

fn print_help() {
    println!(
        "Usage: cache-replacement-bench [OPTIONS]

Options:
  -a, --algorithm NAME   Which algorithm to run: clock, arc, lirs, 2q, or all (default: all)
  -c, --capacity N       Cache size in slots (default: 100)
  -l, --list             List available algorithms and patterns
  -h, --help             Show this help"
    );
}
