use rayon::prelude::*;
use std::time::Instant;

fn blur_sequential(input: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut output = vec![0u8; input.len()];
    
    for y in 1..height-1 {
        for x in 1..width-1 {
            let idx = (y * width + x) * 3;
            
            for c in 0..3 {
                let mut sum = 0u32;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let ny = (y as i32 + dy) as usize;
                        let nx = (x as i32 + dx) as usize;
                        let nidx = (ny * width + nx) * 3 + c;
                        sum += input[nidx] as u32;
                    }
                }
                output[idx + c] = (sum / 9) as u8;
            }
        }
    }
    
    output
}

fn blur_parallel(input: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut output = vec![0u8; input.len()];
    
    output.par_chunks_mut(width * 3)
        .enumerate()
        .skip(1)
        .take(height - 2)
        .for_each(|(y, row)| {
            for x in 1..width-1 {
                let idx = x * 3;
                
                for c in 0..3 {
                    let mut sum = 0u32;
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            let ny = (y as i32 + dy) as usize;
                            let nx = (x as i32 + dx) as usize;
                            let nidx = (ny * width + nx) * 3 + c;
                            sum += input[nidx] as u32;
                        }
                    }
                    row[idx + c] = (sum / 9) as u8;
                }
            }
        });
    
    output
}

pub fn image_blur_test() {
    let width = 1920;
    let height = 1080;
    let data: Vec<u8> = (0..width * height * 3)
        .map(|i| (i % 256) as u8)
        .collect();
    
    println!("Обробка зображення {}x{}", width, height);
    
    let start = Instant::now();
    let _result_seq = blur_sequential(&data, width, height);
    let duration_seq = start.elapsed();
    println!("Послідовно: {:?}", duration_seq);
    
    let start = Instant::now();
    let _result_par = blur_parallel(&data, width, height);
    let duration_par = start.elapsed();
    println!("Паралельно: {:?}", duration_par);
    
    println!("Прискорення: {:.2}x", 
             duration_seq.as_secs_f64() / duration_par.as_secs_f64());
}