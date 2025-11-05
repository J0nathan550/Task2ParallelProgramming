use rayon::prelude::*;
use std::time::Instant;

const BLOCK_SIZE: usize = 64;
const MATRIX_SIZE: usize = 2048;

type Matrix = Vec<Vec<f64>>;

// Створення тестової матриці
fn create_matrix(rows: usize, cols: usize) -> Matrix {
    (0..rows)
        .map(|i| (0..cols).map(|j| ((i + j) as f64) / 10.0).collect())
        .collect()
}

// Наївна послідовна версія (для порівняння)
fn multiply_naive(a: &Matrix, b: &Matrix) -> Matrix {
    let n = a.len();
    let mut result = vec![vec![0.0; n]; n];
    
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                result[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    
    result
}

// Послідовна версія з блоковою оптимізацією
fn multiply_sequential_blocked(a: &Matrix, b: &Matrix) -> Matrix {
    let n = a.len();
    let mut result = vec![vec![0.0; n]; n];
    
    // Три зовнішні цикли по блоках
    for i in (0..n).step_by(BLOCK_SIZE) {
        for j in (0..n).step_by(BLOCK_SIZE) {
            for k in (0..n).step_by(BLOCK_SIZE) {
                // Межі поточного блоку
                let i_end = (i + BLOCK_SIZE).min(n);
                let j_end = (j + BLOCK_SIZE).min(n);
                let k_end = (k + BLOCK_SIZE).min(n);
                
                // Три внутрішні цикли всередині блоку
                // Порядок i-k-j для кращого використання кешу
                for ii in i..i_end {
                    for kk in k..k_end {
                        let a_val = a[ii][kk];
                        for jj in j..j_end {
                            result[ii][jj] += a_val * b[kk][jj];
                        }
                    }
                }
            }
        }
    }
    
    result
}

// Паралельна версія з блоковою оптимізацією
fn multiply_parallel_blocked(a: &Matrix, b: &Matrix) -> Matrix {
    let n = a.len();
    let mut result = vec![vec![0.0; n]; n];
    
    // Паралелізація по блоках рядків
    result.par_chunks_mut(BLOCK_SIZE)
        .enumerate()
        .for_each(|(block_i, block_rows)| {
            let i_start = block_i * BLOCK_SIZE;
            let i_end = (i_start + BLOCK_SIZE).min(n);
            
            // Для кожного блоку рядків виконуємо блокове множення
            for j in (0..n).step_by(BLOCK_SIZE) {
                for k in (0..n).step_by(BLOCK_SIZE) {
                    let j_end = (j + BLOCK_SIZE).min(n);
                    let k_end = (k + BLOCK_SIZE).min(n);
                    
                    // Внутрішні цикли всередині блоку
                    for ii in i_start..i_end {
                        let local_i = ii - i_start;
                        for kk in k..k_end {
                            let a_val = a[ii][kk];
                            for jj in j..j_end {
                                block_rows[local_i][jj] += a_val * b[kk][jj];
                            }
                        }
                    }
                }
            }
        });
    
    result
}

pub fn matrix_test() {
    println!("Множення матриць {}x{}", MATRIX_SIZE, MATRIX_SIZE);
    println!("Розмір блоку: {}", BLOCK_SIZE);
    println!();
    
    // Створення тестових матриць
    println!("Створення матриць...");
    let matrix_a = create_matrix(MATRIX_SIZE, MATRIX_SIZE);
    let matrix_b = create_matrix(MATRIX_SIZE, MATRIX_SIZE);
    println!("Матриці створено");
    println!();
    
    // Тестування наївної версії (тільки для малих розмірів)
    if MATRIX_SIZE <= 512 {
        println!("=== Наївна послідовна версія ===");
        let start = Instant::now();
        let _result_naive = multiply_naive(&matrix_a, &matrix_b);
        let duration_naive = start.elapsed();
        println!("Час виконання: {:?}", duration_naive);
        println!();
    }
    
    // Тестування послідовної блокової версії
    println!("=== Послідовна версія з блоковою оптимізацією ===");
    let start = Instant::now();
    let result_seq = multiply_sequential_blocked(&matrix_a, &matrix_b);
    let duration_seq = start.elapsed();
    println!("Час виконання: {:?}", duration_seq);
    println!();
    
    // Тестування паралельної блокової версії
    println!("=== Паралельна версія з блоковою оптимізацією ===");
    let start = Instant::now();
    let result_par = multiply_parallel_blocked(&matrix_a, &matrix_b);
    let duration_par = start.elapsed();
    println!("Час виконання: {:?}", duration_par);
    println!();
    
    // Розрахунок прискорення
    println!("=== Результати ===");
    println!("Прискорення: {:.2}x", 
             duration_seq.as_secs_f64() / duration_par.as_secs_f64());
    println!();
    
    // Перевірка коректності результатів
    println!("Перевірка коректності...");
    let epsilon: f64 = 1e-8;
    let mut max_diff:f64 = 0.0;
    let mut errors:i32 = 0;
    
    for i in 0..MATRIX_SIZE {
        for j in 0..MATRIX_SIZE {
            let diff = (result_seq[i][j] - result_par[i][j]).abs();
            if diff > epsilon {
                errors += 1;
            }
            max_diff = max_diff.max(diff);
        }
    }
    
    if errors == 0 {
        println!("✓ Результати співпадають!");
        println!("  Максимальна різниця: {:.2e}", max_diff);
    } else {
        println!("✗ Знайдено {} розбіжностей", errors);
        println!("  Максимальна різниця: {:.2e}", max_diff);
    }
    
    // Додаткова інформація
    println!();
    println!("=== Інформація про систему ===");
    println!("Кількість логічних ядер: {}", num_cpus::get());
    println!("Розмір матриці: {} елементів", MATRIX_SIZE * MATRIX_SIZE);
    println!("Пам'ять на матрицю: {:.2} МБ", 
             (MATRIX_SIZE * MATRIX_SIZE * 8) as f64 / (1024.0 * 1024.0));
}