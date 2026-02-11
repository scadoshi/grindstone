pub struct Solution;

impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        if strs.is_empty() {
            return String::new();
        }
        if strs.len() == 1 {
            let mut strs = strs;
            return strs.remove(0);
        }
        let mut prefix = String::new();
        let mut p = 0;
        let short = strs
            .iter()
            .fold(None::<&String>, |short, curr| {
                if short.is_some_and(|short| short.len() < curr.len()) {
                    short
                } else {
                    Some(curr)
                }
            })
            .unwrap()
            .clone();
        while let Some(c) = short.chars().nth(p) {
            if strs
                .iter()
                .all(|s| s.chars().nth(p).is_some_and(|cc| c == cc))
            {
                prefix.push(c);
            } else {
                break;
            }
            p += 1;
        }
        prefix
    }
}
