use grindstone::{
    medium::remove_nth_node_from_end_of_list::Solution,
    utils::list_node::{FromNums, ListNode},
};
fn main() {
    println!(
        "{:?}",
        Solution::remove_nth_from_end(ListNode::from_nums([1]), 1)
    );
}
