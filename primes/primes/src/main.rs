use std::{
    // env::args,
    thread::{self, JoinHandle},
    time::Instant,
};

fn is_prime(n: u64) -> bool {
    if n <= 1 {
        return false;
    }

    for i in 2..n {
        if n.is_multiple_of(i) {
            return false;
        }
    }

    true
}

// take in upper bound limit for counting primes
// partition range across num threads
// each thread counts primes in range assigned
// return total sum after joining handle
fn run(limit: u64, num_threads: u64) -> u64 {
    let chunk_size = limit / num_threads;
    let mut handles: Vec<JoinHandle<u64>> = Vec::with_capacity(num_threads as usize);
    for i in 0..num_threads {
        let (lo, hi) = (
            i * chunk_size,
            (if i == num_threads - 1 {
                limit + 1
            } else {
                (i + 1) * chunk_size
            }),
        );
        handles.push(thread::spawn(move || {
            let mut count: u64 = 0;

            for i in lo..hi {
                if is_prime(i) {
                    count += 1;
                }
            }

            count
        }));
    }

    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

fn main() {
    // let args: Vec<String> = args().collect();
    // let limit: u64 = args[1].parse().unwrap();
    // let num_threads: u64 = args[2].parse().unwrap();

    let test_cases: [(u64, u64); 19] = [
        (1000, 1),
        (1000, 2),
        (10000, 1),
        (10000, 2),
        (10000, 4),
        (100000, 1),
        (100000, 2),
        (100000, 4),
        (100000, 8),
        (500000, 1),
        (500000, 2),
        (500000, 4),
        (500000, 8),
        (500000, 18),
        (1000000, 1),
        (1000000, 2),
        (1000000, 4),
        (1000000, 8),
        (1000000, 18),
    ];

    for (limit, num_threads) in test_cases {
        let start = Instant::now();
        let num_primes = run(limit, num_threads);
        let duration = start.elapsed();
        println!(
            "limit: {}, num_threads: {}, primes: {}, duration: {:?}",
            limit, num_threads, num_primes, duration
        );
    }
}
