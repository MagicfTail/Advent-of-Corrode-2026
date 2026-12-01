pub mod template;

// Use this file to add helper functions and additional modules.
pub fn input_to_int_list(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.parse::<i64>().unwrap()).collect()
}
