use std::{cell::RefCell, rc::Rc};

use crate::utils::tree_node::TreeNode;

pub struct Solution;
impl Solution {
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> i32 {
        fn dfs(node: Option<Rc<RefCell<TreeNode>>>, path: &mut Vec<i32>, target: i32) -> i32 {
            let Some(n) = node else {
                return 0;
            };
            path.push(n.borrow().val);
            let mut count = 0;
            let mut sum = 0;
            for i in (0..path.len()).rev() {
                sum += path[i] as i64;
                if sum == target as i64 {
                    count += 1;
                }
            }
            count += dfs(n.borrow().left.clone(), path, target);
            count += dfs(n.borrow().right.clone(), path, target);
            path.pop();
            count
        }
        dfs(root, &mut vec![], target_sum)
    }
}
