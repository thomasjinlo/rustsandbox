Performance benchmark of counting primes utilizing different number of OS threads. Tested on
**m5 pro** with **18 (6 super 12 performance) cores**.
```
% cargo run
   Compiling primes v0.1.0 (/Users/tlo/code/rustsandbox/primes/primes)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
     Running `target/debug/primes`
limit: 1000, num_threads: 1, primes: 168, duration: 1.088167ms
limit: 1000, num_threads: 2, primes: 168, duration: 620.292µs
limit: 10000, num_threads: 1, primes: 1229, duration: 41.533ms
limit: 10000, num_threads: 2, primes: 1229, duration: 23.452375ms
limit: 10000, num_threads: 4, primes: 1229, duration: 13.238375ms
limit: 100000, num_threads: 1, primes: 9592, duration: 2.293833458s
limit: 100000, num_threads: 2, primes: 9592, duration: 1.701269625s
limit: 100000, num_threads: 4, primes: 9592, duration: 1.012394959s
limit: 100000, num_threads: 8, primes: 9592, duration: 557.135083ms
limit: 500000, num_threads: 1, primes: 41538, duration: 50.634166291s
limit: 500000, num_threads: 2, primes: 41538, duration: 38.192634708s
limit: 500000, num_threads: 4, primes: 41538, duration: 22.80912925s
limit: 500000, num_threads: 8, primes: 41538, duration: 12.444347583s
limit: 500000, num_threads: 18, primes: 41538, duration: 5.859188625s
limit: 1000000, num_threads: 1, primes: 78498, duration: 196.3106795s
limit: 1000000, num_threads: 2, primes: 78498, duration: 147.5258715s
limit: 1000000, num_threads: 4, primes: 78498, duration: 87.200507083s
limit: 1000000, num_threads: 8, primes: 78498, duration: 47.268391083s
limit: 1000000, num_threads: 18, primes: 78498, duration: 22.270467292s
```
