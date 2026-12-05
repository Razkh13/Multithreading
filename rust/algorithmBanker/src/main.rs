mod banker;

use banker::is_safe_state;

fn check_and_print(
    case_name: &str,
    available: &[i32],
    allocation: &[Vec<i32>],
    max_demand: &[Vec<i32>],
) {
    println!("{}", case_name);
    
    match is_safe_state(available, allocation, max_demand) {
        Some(seq) => {
            println!("Система находится в БЕЗОПАСНОМ состоянии.");
            print!("Безопасная последовательность: ");
            for (idx, &p) in seq.iter().enumerate() {
                if idx > 0 { print!(" -> "); }
                print!("P{}", p);
            }
            println!();
        }
        None => {
            println!("Система находится в НЕБЕЗОПАСНОМ состоянии! Возможен deadlock.");
        }
    }
    println!();
}

fn main() {
    let available1 = vec![3, 3, 2];
    let allocation1 = vec![
        vec![0, 1, 0], 
        vec![2, 0, 0], 
        vec![3, 0, 2], 
        vec![2, 1, 1], 
        vec![0, 0, 2], 
    ];
    let max1 = vec![
        vec![7, 5, 3], 
        vec![3, 2, 2], 
        vec![9, 0, 2], 
        vec![2, 2, 2], 
        vec![4, 3, 3], 
    ];
    
    check_and_print(
        "случай 1: Безопасный пример", 
        &available1, 
        &allocation1, 
        &max1
    );

    let available2 = vec![1, 1, 1];
    let allocation2 = vec![
        vec![1, 1, 1], 
        vec![2, 0, 0], 
        vec![3, 0, 2], 
        vec![2, 1, 1], 
        vec![0, 0, 2], 
    ];
    
    check_and_print(
        "случай 2: Небезопасный пример", 
        &available2, 
        &allocation2, 
        &max1
    );
}