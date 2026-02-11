pub struct Solution;
impl Solution {
    pub fn num_squares(n: i32) -> i32 {
        let n = n as usize;
        let mut dp = vec![0; n + 1];
        dp[0] = 0;
        for i in 1..=n {
            dp[i] = 1
                + (1..usize::MAX)
                    .take_while(|j| j.pow(2) <= i)
                    .map(|j| dp[i - j.pow(2)])
                    .min()
                    .unwrap();
        }
        dp[n]
    }
}
