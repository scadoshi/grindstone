pub struct Solution;
use std::{collections::HashMap, sync::LazyLock};
static BUTTONS: LazyLock<HashMap<char, Vec<char>>> = LazyLock::new(|| {
    HashMap::from_iter([
        ('2', vec!['a', 'b', 'c']),
        ('3', vec!['d', 'e', 'f']),
        ('4', vec!['g', 'h', 'i']),
        ('5', vec!['j', 'k', 'l']),
        ('6', vec!['m', 'n', 'o']),
        ('7', vec!['p', 'q', 'r', 's']),
        ('8', vec!['t', 'u', 'v']),
        ('9', vec!['w', 'x', 'y', 'z']),
    ])
});
impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        let groups: Vec<&Vec<char>> = digits.chars().flat_map(|ch| BUTTONS.get(&ch)).collect();
        let mut combinations = Vec::<String>::new();
        for (i, gr) in groups.iter().enumerate() {
            if i == 0 {
                combinations.extend(gr.iter().map(|ch| ch.to_string()));
            } else {
                combinations = combinations
                    .iter()
                    .flat_map(|co| gr.iter().map(move |ch| format!("{}{}", co, ch)))
                    .collect();
            }
        }
        combinations
    }
}
