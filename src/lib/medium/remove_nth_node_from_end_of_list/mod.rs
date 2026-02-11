use crate::utils::list_node::ListNode;
pub struct Solution;

impl Solution {
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        dummy.next = head;
        let mut dummy = Some(dummy);
        let mut len = 0;
        let mut temp = &dummy;
        while let Some(node) = temp {
            len += 1;
            temp = &node.next;
        }
        let mut curr = &mut dummy;
        let remove_idx = len - (n + 1);
        for _ in 0..remove_idx {
            if let Some(node) = curr {
                curr = &mut node.next;
            }
        }
        if let Some(node) = curr {
            node.next = node.next.as_mut().and_then(|n| n.next.take());
        }
        dummy.unwrap().next
    }
}
