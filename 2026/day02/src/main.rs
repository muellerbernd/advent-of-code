use std::fs::read_to_string;

fn task1(waypoints: &Vec<char>, program: &Vec<char>) -> Option<usize> {
    let len = waypoints.len();
    let mut pos = 0;
    let mut res = 0;
    for &goal in program {
        let target = waypoints.iter().position(|&w| w == goal)?;
        let dist = (target + len - pos - 1) % len + 1;
        res += dist;
        pos = target;
    }
    Some(res)
}

fn task2(ids: &Vec<char>) -> i32 {
    return 0;
}

fn main() {
    let file_path = "../inputs/aoc_02.txt";
    // let file_path = "test_input.txt";

    let raw_input: String =
        read_to_string(file_path).expect("Should have been able to read the file");
    let waypoints: Vec<char> = "roygbv".chars().collect();
    let program: Vec<char> = raw_input.lines().next().unwrap_or("").chars().collect();

    let task1_solution = task1(&waypoints, &program);
    println!("nugget says 'task1 solution is {}'", task1_solution.unwrap());
    // let task2_solution = task2(&parsed_ids);
    // println!("nugget says 'task2 solution is {}'", task2_solution);
}
