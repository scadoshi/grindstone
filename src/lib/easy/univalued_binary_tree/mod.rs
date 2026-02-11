use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

pub struct Solution;

fn helper(node: Option<Rc<RefCell<TreeNode>>>, val: i32) -> bool {
    node.map(|n| {
        n.borrow().val == val
            && helper(n.borrow().left.clone(), val)
            && helper(n.borrow().right.clone(), val)
    })
    .unwrap_or(true)
}

impl Solution {
    pub fn is_unival_tree(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        root.map(|r| helper(Some(r.clone()), r.borrow().val))
            .unwrap_or(true)
    }
}
