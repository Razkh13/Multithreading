mod domino;

use domino::{get_domino_index, generate_data, print_missing};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Instant;

fn read_number(prompt: &str) -> usize {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Ошибка чтения");
    input.trim().parse().expect("Ошибка: введите число")
}

fn main() {
    let array_size = read_number("Размер массива (до 500000000): ");
    if array_size > 500_000_000 || array_size == 0 {
        println!("Ошибка: размер массива должен быть от 1 до 500 000 000.");
        return;
    }

    let num_threads = read_number("Количество потоков (до 64): ");
    if num_threads > 64 || num_threads == 0 {
        println!("Ошибка: некорректное число потоков.");
        return;
    }

    let max_pip = read_number("Максимальное значение на грани (от 0 до 9): ");
    if max_pip > 9 {
        println!("Ошибка: максимальное значение от 0 до 9.");
        return;
    }
    
    let m1_a = read_number("Потерянная кость 1, грань A: ");
    let m1_b = read_number("Потерянная кость 1, грань B: ");
    let m2_a = read_number("Потерянная кость 2, грань A: ");
    let m2_b = read_number("Потерянная кость 2, грань B: ");

    println!("\nГенерация данных...");
    let data = generate_data(array_size, max_pip, (m1_a, m1_b), (m2_a, m2_b));
    let total_dominoes = (max_pip + 1) * (max_pip + 1);

    let found1: Vec<AtomicBool> = (0..total_dominoes).map(|_| AtomicBool::new(false)).collect();
    let start1 = Instant::now();
    for d in &data {
        found1[get_domino_index(d.a, d.b, max_pip)].store(true, Ordering::Relaxed);
    }
    let time1 = start1.elapsed().as_secs_f64() * 1000.0;

    let found2: Vec<AtomicBool> = (0..total_dominoes).map(|_| AtomicBool::new(false)).collect();
    let start2 = Instant::now();
    let chunk_size = data.len() / num_threads;

    thread::scope(|s| {
        for t in 0..num_threads {
            let start = t * chunk_size;
            let end = if t == num_threads - 1 { data.len() } else { start + chunk_size };
            let chunk = &data[start..end];
            let found_ref = &found2;

            s.spawn(move || {
                for d in chunk {
                    found_ref[get_domino_index(d.a, d.b, max_pip)].store(true, Ordering::Relaxed);
                }
            });
        }
    });

    let time2 = start2.elapsed().as_secs_f64() * 1000.0;

    println!("\nВремя (1 поток):        {:.3} ms", time1);
    println!("Время ({} потоков): {:.3} ms", num_threads, time2);
    println!("Ускорение:              {:.2}x\n", time1 / time2);

    print_missing(&found2, max_pip);
}