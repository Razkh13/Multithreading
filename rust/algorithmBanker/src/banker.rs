pub fn is_safe_state(
    available: &[i32],
    allocation: &[Vec<i32>],
    max_demand: &[Vec<i32>],
) -> Option<Vec<usize>> {
    let num_processes = allocation.len();
    if num_processes == 0 {
        return Some(Vec::new());
    }
    let num_resources = available.len();

    let mut need = vec![vec![0; num_resources]; num_processes];
    for i in 0..num_processes {
        for j in 0..num_resources {
            need[i][j] = max_demand[i][j] - allocation[i][j];
        }
    }

    let mut work = available.to_vec();
    let mut finish = vec![false; num_processes];
    let mut safe_sequence = Vec::with_capacity(num_processes);

    let mut count = 0;
    while count < num_processes {
        let mut found = false;
        
        for i in 0..num_processes {
            if !finish[i] {
                let can_finish = (0..num_resources).all(|j| need[i][j] <= work[j]);

                if can_finish {
                    for j in 0..num_resources {
                        work[j] += allocation[i][j];
                    }
                    safe_sequence.push(i);
                    finish[i] = true;
                    found = true;
                    count += 1;
                }
            }
        }
        
        if !found {
            return None;
        }
    }
    Some(safe_sequence)
}