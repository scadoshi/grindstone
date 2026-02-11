pub struct Solution;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        if s.len() < 2 {
            return s.len() as i32;
        }
        let mut start = 0;
        let mut end = 0;
        let mut window = std::collections::HashSet::<char>::from([s.chars().nth(end).unwrap()]);
        let mut longest = 0;
        while let Some(next) = s.chars().nth(end + 1) {
            while window.contains(&next) {
                window.remove(&s.chars().nth(start).unwrap());
                start += 1;
            }
            window.insert(next);
            end += 1;
            let current = end - start + 1;
            if current > longest {
                longest = current;
            }
        }
        longest as i32
    }
}
