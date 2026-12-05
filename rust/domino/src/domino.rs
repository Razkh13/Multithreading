use std::sync::atomic::{AtomicBool, Ordering};

pub struct Domino {
    pub a: usize,
    pub b: usize,
}

pub fn get_domino_index(a: usize, b: usize, max_pip: usize) -> usize {
    let (x, y) = if a > b { (b, a) } else { (a, b) };
    x * (max_pip + 1) + y
}

pub fn generate_data(
    size: usize, 
    max_pip: usize, 
    miss1: (usize, usize), 
    miss2: (usize, usize)
) -> Vec<Domino> {
    let mut data = Vec::with_capacity(size);
    let mut state: u64 = 42;
    
    while data.len() < size {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = ((state >> 33) as usize) % (max_pip + 1);
        
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = ((state >> 33) as usize) % (max_pip + 1);
        
        let is_miss1 = (a == miss1.0 && b == miss1.1) || (a == miss1.1 && b == miss1.0);
        let is_miss2 = (a == miss2.0 && b == miss2.1) || (a == miss2.1 && b == miss2.0);
        
        if is_miss1 || is_miss2 {
            continue;
        }
        data.push(Domino { a, b });
    }
    data
}

pub fn print_missing(found: &[AtomicBool], max_pip: usize) {
    print!("Недостающие кости домино: ");
    let mut any_missing = false;
    for i in 0..=max_pip {
        for j in i..=max_pip {
            if !found[i * (max_pip + 1) + j].load(Ordering::Relaxed) {
                print!("[{}|{}] ", i, j);
                any_missing = true;
            }
        }
    }
    if !any_missing {
        print!("Нет, набор полный!");
    }
    println!();
}