use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

trait DepthFinder {
    fn find_depth(self) -> i32;
}

impl DepthFinder for Option<Rc<RefCell<TreeNode>>> {
    fn find_depth(self) -> i32 {
        self.map(|node| {
            1 + node
                .borrow()
                .left
                .clone()
                .find_depth()
                .max(node.borrow().right.clone().find_depth())
        })
        .unwrap_or(0)
    }
}

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        root.find_depth()
    }
}
