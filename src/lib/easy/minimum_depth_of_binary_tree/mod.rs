use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

impl Solution {
    pub fn min_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let Some(root) = root else {
            return 0;
        };
        let mut queue = std::collections::VecDeque::from([root]);
        let mut depth = 1;
        'main: while !queue.is_empty() {
            for _ in 0..queue.len() {
                let node = queue.pop_front().unwrap();
                match (node.borrow().left.clone(), node.borrow().right.clone()) {
                    (None, None) => break 'main,
                    (Some(l), None) => queue.push_back(l),
                    (None, Some(r)) => queue.push_back(r),
                    (Some(l), Some(r)) => {
                        queue.push_back(l);
                        queue.push_back(r)
                    }
                }
            }
            depth += 1;
        }
        depth
    }
}
