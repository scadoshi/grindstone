pub struct Solution;

use std::cell::RefCell;
use std::rc::Rc;

use crate::utils::tree_node::TreeNode;

impl Solution {
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        p == q
    }
}
