pub struct Solution;

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut l = list1;
        let mut ll = list2;
        let mut dummy = Box::new(ListNode::new(0));
        let mut current = &mut dummy;
        while l.is_some() || ll.is_some() {
            match (l.as_mut(), ll.as_mut()) {
                (Some(n), Some(nn)) => {
                    if n.val < nn.val {
                        current.next = Some(Box::new(ListNode::new(n.val)));
                        l = l.unwrap().next;
                    } else {
                        current.next = Some(Box::new(ListNode::new(nn.val)));
                        ll = ll.unwrap().next;
                    }
                    current = current.next.as_mut().unwrap();
                }
                (Some(n), None) => {
                    current.next = Some(Box::new(ListNode::new(n.val)));
                    l = l.unwrap().next;
                    current = current.next.as_mut().unwrap();
                }
                (None, Some(nn)) => {
                    current.next = Some(Box::new(ListNode::new(nn.val)));
                    ll = ll.unwrap().next;
                    current = current.next.as_mut().unwrap();
                }
                (None, None) => (), // unreachable
            }
        }
        dummy.next
    }
}
