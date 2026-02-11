pub struct Solution;
impl Solution {
    pub fn num_decodings(s: String) -> i32 {
        if s.is_empty()
            || &s[0..1] == "0"
            || (s.len() == 2 && s[0..1].parse::<i32>().unwrap() > 2 && &s[1..2] == "0")
        {
            return 0;
        }
        let mut dp = vec![0; s.len()];
        dp[0] = 1;
        for i in 1..s.len() {
            let single: i32 = s[i..i + 1].parse().unwrap();
            let double: i32 = s[i - 1..=i].parse().unwrap();
            if single > 0 {
                dp[i] = dp[i - 1];
            }
            if double > 9 && double < 27 {
                if i == 1 {
                    dp[i] += 1;
                } else {
                    dp[i] += dp[i - 2];
                }
            }
        }
        dp[s.len() - 1]
    }
}
