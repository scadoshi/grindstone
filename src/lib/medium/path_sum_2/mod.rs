use crate::utils::tree_node::TreeNode;

use std::cell::RefCell;
use std::rc::Rc;

pub struct Solution;
impl Solution {
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> Vec<Vec<i32>> {
        let mut stack = Vec::<(Vec<i32>, Rc<RefCell<TreeNode>>)>::new();
        let mut output = vec![];
        if let Some(r) = root {
            stack.push((vec![r.borrow().val], r.clone()));
        }
        while let Some((nums, node)) = stack.pop() {
            [node.borrow().left.clone(), node.borrow().right.clone()]
                .into_iter()
                .for_each(|child| {
                    if let Some(c) = child {
                        let mut nums = nums.clone();
                        nums.push(c.borrow().val);
                        stack.push((nums, c.clone()));
                    }
                });
            if node.borrow().left.is_none()
                && node.borrow().right.is_none()
                && nums.iter().sum::<i32>() == target_sum
            {
                output.push(nums);
            }
        }
        output
    }
}
