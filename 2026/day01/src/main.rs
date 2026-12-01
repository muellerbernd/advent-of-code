use indexmap::IndexMap;
use std::collections::HashMap;
use std::fs::read_to_string;

fn parse_ids(lines: &Vec<&str>) -> IndexMap<i32, i32> {
    let mut ids: IndexMap<i32, i32> = IndexMap::new();
    for line in lines {
        let id: i32 = line.parse().unwrap();
        *ids.entry(id).or_insert(0) += 1;
    }
    ids.sort_by(|_, v1, _, v2| v2.cmp(v1));
    return ids;
}

fn task1(ids: &IndexMap<i32, i32>) -> i32 {
    let mut res = 1;
    for (k, _) in ids.iter().take(3) {
        res *= k;
    }
    return res;
}
fn task2(ids: &IndexMap<i32, i32>) -> i32 {
    let mut res = 1;
    for (k, _) in ids.iter().rev().take(3) {
        res *= k;
    }
    return res;
}


fn main() {
    let file_path = "../inputs/aoc_01.txt";
    // let file_path = "test_input.txt";

    let raw_input: String =
        read_to_string(file_path).expect("Should have been able to read the file");
    let parsed_ids = parse_ids(&raw_input.lines().collect());

    let task1_solution = task1(&parsed_ids);
    println!("nugget says 'task1 solution is {}'", task1_solution);
    let task2_solution = task2(&parsed_ids);
    println!("nugget says 'task2 solution is {}'", task2_solution);
}
