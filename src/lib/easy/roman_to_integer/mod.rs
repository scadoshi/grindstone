pub struct Solution;

static RN: std::sync::OnceLock<std::collections::HashMap<char, i32>> = std::sync::OnceLock::new();

impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        RN.get_or_init(|| {
            std::collections::HashMap::<char, i32>::from([
                ('I', 1),
                ('V', 5),
                ('X', 10),
                ('L', 50),
                ('C', 100),
                ('D', 500),
                ('M', 1000),
            ])
        });
        s.chars().enumerate().fold(0, |acc, (i, c)| {
            let val = RN.get().unwrap().get(&c).unwrap();
            if i == s.len() - 1 {
                acc + val
            } else {
                let nval = RN
                    .get()
                    .unwrap()
                    .get(&s.chars().nth(i + 1).unwrap())
                    .unwrap();
                if val >= nval {
                    acc + val
                } else {
                    acc - val
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roman_to_int() {
        assert_eq!(Solution::roman_to_int("IX".to_string()), 9);
        assert_eq!(Solution::roman_to_int("I".to_string()), 1);
        assert_eq!(Solution::roman_to_int("XII".to_string()), 12);
    }
}
