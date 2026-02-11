pub struct Solution;

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups = std::collections::HashMap::<Vec<char>, Vec<String>>::new();
        for s in strs {
            let mut key = s.chars().collect::<Vec<char>>();
            key.sort();
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect::<Vec<Vec<String>>>()
    }
}
