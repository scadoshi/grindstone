pub struct Solution;

impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        if amount == 0 {
            return 0;
        }
        if coins.len() == 1 {
            if amount % coins[0] == 0 {
                return amount / coins[0];
            } else {
                return -1;
            }
        }
        let mut dp = vec![None::<i32>; amount as usize + 1];
        coins.iter().for_each(|c| {
            if let Some(value) = dp.get_mut(*c as usize) {
                *value = Some(1);
            }
        });
        for amount in 1..=amount {
            let Ok(i) = usize::try_from(amount) else {
                continue;
            };
            for denomination in coins.iter() {
                if let Ok(index) = usize::try_from(amount - denomination)
                    && let Some(Some(value)) = dp.get(index)
                {
                    if let Some(stored) = dp[i] {
                        dp[i] = Some(stored.min(*value + 1));
                    } else {
                        dp[i] = Some(*value + 1);
                    }
                }
            }
        }
        dp[amount as usize].unwrap_or(-1)
    }
}
