use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

impl Solution {
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut output = Vec::<Vec<i32>>::new();
        let Some(root) = root else {
            return output;
        };
        let mut queue = VecDeque::<Rc<RefCell<TreeNode>>>::from([root]);
        while !queue.is_empty() {
            output.push(vec![]);
            for _ in 0..queue.len() {
                if let Some(node) = queue.pop_front() {
                    if let Some(latest) = output.last_mut() {
                        latest.push(node.borrow().val);
                    }
                    if let Some(left) = &node.borrow().left {
                        queue.push_back(left.clone());
                    }
                    if let Some(right) = &node.borrow().right {
                        queue.push_back(right.clone());
                    }
                }
            }
        }
        output
    }
}
