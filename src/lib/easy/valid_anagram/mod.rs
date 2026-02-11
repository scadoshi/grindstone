use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        let smap = s.chars().fold(HashMap::<char, usize>::new(), |mut m, c| {
            *m.entry(c).or_insert(0) += 1;
            m
        });
        let tmap = t.chars().fold(HashMap::<char, usize>::new(), |mut m, c| {
            *m.entry(c).or_insert(0) += 1;
            m
        });
        tmap == smap
    }
}
