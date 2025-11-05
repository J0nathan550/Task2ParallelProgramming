use rayon::prelude::*;
use std::time::Instant;

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn parallel_fibonacci(n: u64) -> u64 {
    const THRESHOLD: u64 = 30;
    
    if n <= THRESHOLD {
        fibonacci(n)
    } else {
        let (a, b) = rayon::join(
            || parallel_fibonacci(n - 1),
            || parallel_fibonacci(n - 2),
        );
        a + b
    }
}

pub fn fibonacci_test() {
    let numbers = vec![35, 36, 37, 38, 39, 40];
    
    println!("Послідовні обчислення:");
    let start = Instant::now();
    let results_seq: Vec<u64> = numbers
        .iter()
        .map(|&n| {
            let result = fibonacci(n);
            println!("fib({}) = {}", n, result);
            result
        })
        .collect();
    let duration_seq = start.elapsed();
    
    println!("\nПаралельні обчислення:");
    let start = Instant::now();
    let results_par: Vec<u64> = numbers
        .par_iter()
        .map(|&n| {
            let result = parallel_fibonacci(n);
            println!("fib({}) = {}", n, result);
            result
        })
        .collect();
    let duration_par = start.elapsed();
    
    println!("\nЧас виконання:");
    println!("Послідовно: {:?}", duration_seq);
    println!("Паралельно: {:?}", duration_par);
    println!("Прискорення: {:.2}x", 
             duration_seq.as_secs_f64() / duration_par.as_secs_f64());
    
    assert_eq!(results_seq, results_par);
}
