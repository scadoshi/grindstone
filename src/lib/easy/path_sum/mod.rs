pub struct Solution;
use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

impl Solution {
    pub fn has_path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> bool {
        let mut stack = Vec::<(i32, Rc<RefCell<TreeNode>>)>::new();
        if let Some(r) = root {
            stack.push((r.borrow().val, r.clone()));
        }
        while let Some((acc, node)) = stack.pop() {
            [node.borrow().left.clone(), node.borrow().right.clone()]
                .into_iter()
                .for_each(|node| {
                    if let Some(n) = node {
                        stack.push((acc + n.borrow().val, n.clone()));
                    }
                });
            if node.borrow().left.is_none() && node.borrow().right.is_none() && acc == target_sum {
                return true;
            }
        }
        false
    }
}
