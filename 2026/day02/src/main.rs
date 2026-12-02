use std::fs::read_to_string;

fn get_dist_matr() -> Vec<Vec<usize>> {
    let c_vec: Vec<char> = "roygbv".chars().collect();
    let n = c_vec.len();
    let matr: Vec<Vec<usize>> = (0..n)
        .map(|start| {
            (0..n)
                .map(|target| {
                    if start == target {
                        n
                    } else {
                        (target + n - start) % n
                    }
                })
                .collect()
        })
        .collect();
    matr
}

fn task1(program: &str) -> usize {
    let matrix = get_dist_matr();
    let source: Vec<char> = "roygbv".chars().collect();

    let mut current = 0; // Start at 'r'
    let mut total = 0;

    for character in program.chars() {
        let target = source
            .iter()
            .position(|&c| c == character)
            .expect("Character not found in source");

        total += matrix[current][target];
        current = target;
    }

    total
}

fn task2(program: &str) -> (String, usize) {
    let source: Vec<char> = "roygbv".chars().collect();
    let mut counts = [0usize; 6];
    for character in program.chars() {
        let index = source.iter().position(|&c| c == character).unwrap();
        counts[index] += 1;
    }
    let mut sorted = String::with_capacity(program.len());
    for i in [0, 5, 4, 3, 2, 1] {
        for _ in 0..counts[i] {
            sorted.push(source[i]);
        }
    }
    let score = task1(&sorted);
    (sorted, score)
}

fn main() {
    let file_path = "../inputs/aoc_02.txt";
    // let file_path = "test_input.txt";

    let raw_input: String =
        read_to_string(file_path).expect("Should have been able to read the file");
    let program = raw_input.lines().next().unwrap_or("");

    let task1_solution = task1(&program);
    println!("nugget says 'task1 solution is {}'", task1_solution);
    let (best_program, task2_solution) = task2(program);
    println!(
        "nugget says 'task2 solution is {} with best program {}'",
        task2_solution, best_program
    );
}
