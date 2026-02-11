pub struct Solution;

impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut min_price = None::<i32>;
        let mut max_profit = 0;
        for p in prices {
            if let Some(pp) = min_price {
                if p < pp {
                    min_price = Some(p);
                }
                if p - pp > max_profit {
                    max_profit = p - pp;
                }
            } else {
                min_price = Some(p);
            }
        }
        max_profit
    }
}
