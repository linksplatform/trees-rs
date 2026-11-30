mod common;

use common::TestTree;
use platform_trees::{IterativeSizeBalancedTree, RecursiveSizeBalancedTree};

fn assert_balanced(tree: &TestTree, root: usize, count: usize) -> usize {
    fn validate(tree: &TestTree, root: usize, min: usize, max: usize) -> (usize, usize) {
        if root == 0 {
            return (0, 0);
        }
        assert!(min < root && root < max, "invalid ordering at {root}");
        let node = tree.nodes[root];
        let (left_size, left_height) = validate(tree, node.left, min, root);
        let (right_size, right_height) = validate(tree, node.right, root, max);
        let size = |node| {
            tree.nodes
                .get(node)
                .map_or(0, |node: &common::TreeNode| node.size)
        };
        let left = tree.nodes[node.left];
        let right = tree.nodes[node.right];
        assert!(
            right_size >= size(left.left).max(size(left.right))
                && left_size >= size(right.left).max(size(right.right)),
            "node {root} violates Chen's invariant"
        );
        assert_eq!(node.size, left_size + right_size + 1, "size at {root}");
        (node.size, 1 + left_height.max(right_height))
    }

    let (size, height) = validate(tree, root, 0, tree.nodes.len());
    assert_eq!(size, count);
    let (mut previous, mut minimum) = (0, 1);
    for _ in 0..height {
        assert!(count >= minimum, "height {height} exceeds the AVL bound");
        (previous, minimum) = (minimum, minimum + previous + 1);
    }
    height
}

#[test]
fn interleaved_attachments_keep_every_subtree_balanced() {
    let mut tree = TestTree::new(4096);
    let mut root = 0;
    for (count, node) in (1..=2048).flat_map(|key| [key, key + 2048]).enumerate() {
        unsafe { tree.attach(&raw mut root, node) };
        assert_balanced(&tree, root, count + 1);
    }
}

#[test]
fn deleting_from_a_complete_tree_preserves_balance() {
    let (mut iterative, mut iterative_root) = TestTree::complete(5);
    let (mut recursive, mut recursive_root) = TestTree::complete(5);
    assert_balanced(&iterative, iterative_root, 31);
    for (index, node) in common::LEGACY_DELETE_ORDER.into_iter().enumerate() {
        unsafe {
            iterative.detach(&raw mut iterative_root, node);
            recursive.detach_recursive(&raw mut recursive_root, node);
        }
        assert_balanced(&iterative, iterative_root, 30 - index);
        assert_eq!(iterative_root, recursive_root);
        assert_eq!(iterative.nodes, recursive.nodes);
    }
}

fn update(
    tree: &mut impl IterativeSizeBalancedTree<usize>,
    root: &mut usize,
    node: usize,
    insert: bool,
    recursive: bool,
) {
    unsafe {
        match (recursive, insert) {
            (false, true) => tree.attach(root, node),
            (false, false) => tree.detach(root, node),
            (true, true) => tree.attach_recursive(root, node),
            (true, false) => tree.detach_recursive(root, node),
        }
    }
}

#[test]
fn adversarial_insertions_and_deletions_keep_the_same_shape() {
    for order in [
        (1..=256).collect::<Vec<_>>(),
        (1..=256).rev().collect(),
        (1..=128).flat_map(|key| [key, key + 128]).collect(),
        (1..=128).flat_map(|key| [key, 257 - key]).collect(),
    ] {
        let mut recursive = TestTree::new(256);
        let mut iterative = TestTree::new(256);
        let (mut recursive_root, mut iterative_root) = (0, 0);
        let mut present = [false; 257];
        let mut count = 0;
        let random = (0_u32..512).scan(917_331_u32, |state, _| {
            *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            Some(1 + (*state >> 24) as usize)
        });
        for node in order
            .iter()
            .copied()
            .chain(random)
            .chain(order.iter().copied())
        {
            let insert = !present[node];
            present[node] = insert;
            update(&mut recursive, &mut recursive_root, node, insert, true);
            update(&mut iterative, &mut iterative_root, node, insert, false);
            if insert {
                count += 1;
            } else {
                count -= 1;
                assert_eq!(iterative.nodes[node], common::TreeNode::default());
            }
            assert_eq!(recursive_root, iterative_root);
            assert_eq!(recursive.nodes, iterative.nodes);
            assert_balanced(&iterative, iterative_root, count);
            assert_eq!(unsafe { iterative.contains(node, iterative_root) }, insert);
        }
    }
}

fn permutations(values: &mut [usize], start: usize, check: &mut impl FnMut(&[usize])) {
    if start == values.len() {
        check(values);
    } else {
        for index in start..values.len() {
            values.swap(start, index);
            permutations(values, start + 1, check);
            values.swap(start, index);
        }
    }
}

#[test]
fn all_eight_key_insertion_orders_and_removals_preserve_the_invariant() {
    permutations(&mut [1, 2, 3, 4, 5, 6, 7, 8], 0, &mut |keys| {
        let mut iterative = TestTree::new(8);
        let mut recursive = TestTree::new(8);
        let (mut iterative_root, mut recursive_root) = (0, 0);
        for (index, &node) in keys.iter().enumerate() {
            update(&mut iterative, &mut iterative_root, node, true, false);
            update(&mut recursive, &mut recursive_root, node, true, true);
            assert_balanced(&iterative, iterative_root, index + 1);
            assert_eq!(iterative_root, recursive_root);
            assert_eq!(iterative.nodes, recursive.nodes);
        }
        // Try each first deletion against every insertion order.
        for &node in keys {
            let mut iterative = TestTree {
                nodes: iterative.nodes.clone(),
            };
            let mut recursive = TestTree {
                nodes: recursive.nodes.clone(),
            };
            let (mut iterative_root, mut recursive_root) = (iterative_root, recursive_root);
            update(&mut iterative, &mut iterative_root, node, false, false);
            update(&mut recursive, &mut recursive_root, node, false, true);
            assert_balanced(&iterative, iterative_root, 7);
            assert_eq!(iterative_root, recursive_root);
            assert_eq!(iterative.nodes, recursive.nodes);
        }
    });
}

fn vine(count: usize, descending: bool) -> (TestTree, usize) {
    let mut tree = TestTree::new(count + 2);
    for (index, node) in tree.nodes.iter_mut().enumerate().take(count + 1).skip(1) {
        if descending {
            node.left = index - 1;
            node.size = index;
        } else {
            node.right = if index == count { 0 } else { index + 1 };
            node.size = count - index + 1;
        }
    }
    (tree, if descending { count } else { 1 })
}

#[test]
fn legacy_mutations_rebuild_before_following_a_deep_path() {
    const COUNT: usize = 4096;
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            for recursive in [true, false] {
                let (tree, mut root) = vine(COUNT, false);
                let mut tree = InspectedTree::with_storage(tree.nodes);
                update(&mut tree, &mut root, COUNT + 1, true, recursive);
                assert_balanced(
                    &TestTree {
                        nodes: tree.storage.clone(),
                    },
                    root,
                    COUNT + 1,
                );

                let (tree, mut root) = vine(COUNT, true);
                let mut tree = InspectedTree::with_storage(tree.nodes);
                update(&mut tree, &mut root, 1, false, recursive);
                assert_balanced(
                    &TestTree {
                        nodes: tree.storage.clone(),
                    },
                    root,
                    COUNT - 1,
                );
                assert_eq!(tree.storage[1], common::TreeNode::default());

                // The search finds the root immediately, but the larger
                // subtree's predecessor is at the far end of a legacy vine.
                let (mut tree, _) = vine(COUNT, false);
                let mut root = COUNT + 1;
                tree.nodes[root] = common::TreeNode {
                    left: 1,
                    right: COUNT + 2,
                    size: COUNT + 2,
                };
                tree.nodes[COUNT + 2].size = 1;
                let old_root = root;
                let mut tree = InspectedTree::with_storage(tree.nodes);
                update(&mut tree, &mut root, old_root, false, recursive);
                assert_balanced(
                    &TestTree {
                        nodes: tree.storage.clone(),
                    },
                    root,
                    COUNT + 1,
                );
                assert_eq!(tree.storage[old_root], common::TreeNode::default());
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn unsuccessful_edits_leave_even_legacy_storage_untouched() {
    for recursive in [true, false] {
        let mut empty = TestTree::new(2);
        let mut root = 0;
        update(&mut empty, &mut root, 2, false, recursive);
        assert_eq!(root, 0);

        let (tree, mut root) = vine(128, false);
        let before = tree.nodes.clone();
        let mut tree = InspectedTree::with_storage(tree.nodes);
        for (node, insert) in [(128, true), (129, false), (64, true), (1, true)] {
            update(&mut tree, &mut root, node, insert, recursive);
            assert_eq!(root, 1);
            assert_eq!(tree.storage, before);
        }
    }
}

#[test]
fn complete_rebuild_preserves_order_size_and_node_identity() {
    for count in 0..=128 {
        let (mut tree, mut root) = vine(count, true);
        unsafe { tree.rebuild_complete(&raw mut root) };
        let complete_height = assert_balanced(&tree, root, count);
        assert_eq!(
            complete_height,
            (usize::BITS - count.leading_zeros()) as usize
        );
        for node in 1..=count {
            assert!(unsafe { tree.contains(node, root) });
        }
        // A complete tree has a canonical shape irrespective of input order.
        let (mut forward, mut forward_root) = vine(count, false);
        if count == 0 {
            forward_root = 0;
        }
        unsafe { forward.rebuild_complete(&raw mut forward_root) };
        assert_eq!(root, forward_root);
        assert_eq!(tree.nodes, forward.nodes);
    }
}

#[test]
fn height_bound_supports_all_primitive_widths() {
    use platform_trees::maximum_balanced_height;
    for (size, height) in [
        (0, 0),
        (1, 1),
        (6, 3),
        (7, 4),
        (11, 4),
        (12, 5),
        (255, 11),
        (4097, 16),
        (8192, 18),
        (u128::MAX, 184),
    ] {
        assert_eq!(maximum_balanced_height(size), height);
    }
}

#[test]
fn fills_the_entire_u8_index_range() {
    for recursive in [true, false] {
        let mut tree = common::TestTreeStorage::<u8>::new(255);
        let mut root = 0;
        for key in 1..=u8::MAX {
            unsafe {
                if recursive {
                    tree.attach_recursive(&raw mut root, key);
                } else {
                    tree.attach(&raw mut root, key);
                }
            }
        }
        assert_eq!(tree.nodes[usize::from(root)].size, u8::MAX);
        unsafe { tree.rebuild_complete(&raw mut root) };
        assert_eq!(root, 128);
        assert_eq!(tree.nodes[usize::from(root)].size, u8::MAX);
        for key in (1..=u8::MAX).rev() {
            unsafe {
                if recursive {
                    tree.detach_recursive(&raw mut root, key);
                } else {
                    tree.detach(&raw mut root, key);
                }
            }
        }
        assert_eq!(root, 0);
    }
}

#[derive(Default)]
struct InspectedTree {
    storage: Vec<common::TreeNode>,
    size_reads: std::cell::Cell<usize>,
    rotations: Vec<(bool, usize)>,
    key: Option<fn(usize) -> usize>,
}

impl InspectedTree {
    fn with_storage(storage: Vec<common::TreeNode>) -> Self {
        Self {
            storage,
            ..Self::default()
        }
    }

    fn new(nodes: usize) -> Self {
        Self {
            storage: vec![common::TreeNode::default(); nodes + 1],
            ..Self::default()
        }
    }

    fn compare_key(&self, node: usize) -> usize {
        self.key.map_or(node, |key| key(node))
    }
}

impl RecursiveSizeBalancedTree<usize> for InspectedTree {
    unsafe fn get_mut_left_reference(&mut self, node: usize) -> *mut usize {
        &raw mut self.storage[node].left
    }
    unsafe fn get_mut_right_reference(&mut self, node: usize) -> *mut usize {
        &raw mut self.storage[node].right
    }
    unsafe fn get_left_reference(&self, node: usize) -> *const usize {
        &raw const self.storage[node].left
    }
    unsafe fn get_right_reference(&self, node: usize) -> *const usize {
        &raw const self.storage[node].right
    }
    unsafe fn get_left(&self, node: usize) -> usize {
        assert_ne!(node, 0, "sentinel read");
        self.storage[node].left
    }
    unsafe fn get_right(&self, node: usize) -> usize {
        assert_ne!(node, 0, "sentinel read");
        self.storage[node].right
    }
    unsafe fn get_size(&self, node: usize) -> usize {
        assert_ne!(node, 0, "sentinel read");
        self.size_reads.set(self.size_reads.get() + 1);
        self.storage[node].size
    }
    unsafe fn set_left(&mut self, node: usize, left: usize) {
        self.storage[node].left = left;
    }
    unsafe fn set_right(&mut self, node: usize, right: usize) {
        self.storage[node].right = right;
    }
    unsafe fn set_size(&mut self, node: usize, size: usize) {
        self.storage[node].size = size;
    }
    unsafe fn first_is_to_the_left_of_second(&self, first: usize, second: usize) -> bool {
        self.compare_key(first) < self.compare_key(second)
    }
    unsafe fn first_is_to_the_right_of_second(&self, first: usize, second: usize) -> bool {
        self.compare_key(first) > self.compare_key(second)
    }
    unsafe fn left_rotate(&mut self, root: *mut usize) {
        unsafe {
            self.rotations.push((true, *root));
            *root = self.left_rotate_core(*root);
        }
    }
    unsafe fn right_rotate(&mut self, root: *mut usize) {
        unsafe {
            self.rotations.push((false, *root));
            *root = self.right_rotate_core(*root);
        }
    }
}

impl IterativeSizeBalancedTree<usize> for InspectedTree {}

fn plain_insert(nodes: &mut [common::TreeNode], root: usize, key: usize) -> usize {
    if root == 0 {
        nodes[key].size = 1;
        return key;
    }
    if key < root {
        nodes[root].left = plain_insert(nodes, nodes[root].left, key);
    } else {
        nodes[root].right = plain_insert(nodes, nodes[root].right, key);
    }
    nodes[root].size += 1;
    root
}

fn obeys_chen(nodes: &[common::TreeNode], root: usize) -> bool {
    if root == 0 {
        return true;
    }
    let left = nodes[nodes[root].left];
    let right = nodes[nodes[root].right];
    nodes[left.left].size.max(nodes[left.right].size) <= right.size
        && nodes[right.left].size.max(nodes[right.right].size) <= left.size
        && obeys_chen(nodes, nodes[root].left)
        && obeys_chen(nodes, nodes[root].right)
}

#[test]
fn mutation_variants_rotate_in_the_same_order_and_skip_unnecessary_rotations() {
    let mut keys: Vec<_> = (1..=255).collect();
    let mut state = 38_753_usize;
    for i in (1..keys.len()).rev() {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        keys.swap(i, state % (i + 1));
    }

    let mut recursive = InspectedTree::new(255);
    let mut iterative = InspectedTree::new(255);
    let (mut recursive_root, mut iterative_root) = (0, 0);
    let mut count_rotations = 0;
    for &key in &keys {
        let mut plain = iterative.storage.clone();
        let plain_root = plain_insert(&mut plain, iterative_root, key);
        unsafe {
            recursive.attach_recursive(&raw mut recursive_root, key);
            iterative.attach(&raw mut iterative_root, key);
        }
        assert_eq!(recursive.rotations, iterative.rotations);
        assert_eq!(
            iterative.rotations.is_empty(),
            obeys_chen(&plain, plain_root)
        );
        count_rotations += iterative.rotations.len();
        recursive.rotations.clear();
        iterative.rotations.clear();
        assert_eq!(recursive_root, iterative_root);
        assert_eq!(recursive.storage, iterative.storage);
    }
    assert!(count_rotations < 2 * keys.len());
    assert!(iterative.size_reads.get() < recursive.size_reads.get());

    for key in keys {
        unsafe {
            recursive.detach_recursive(&raw mut recursive_root, key);
            iterative.detach(&raw mut iterative_root, key);
        }
        assert_eq!(recursive.rotations, iterative.rotations);
        recursive.rotations.clear();
        iterative.rotations.clear();
    }
    assert_eq!((recursive_root, iterative_root), (0, 0));
}

#[test]
fn complete_level_order_needs_no_rotations() {
    let mut tree = InspectedTree::new(127);
    let mut root = 0;
    for level in 0..7 {
        let step = 1 << (7 - level);
        for key in (step / 2..128).step_by(step) {
            unsafe { tree.attach(&raw mut root, key) };
        }
    }
    assert_eq!(tree.rotations, []);
    assert_eq!(tree.storage[root].size, 127);
}

#[test]
fn equivalent_keys_and_empty_neighbor_subtrees_are_handled_without_writes() {
    let mut tree = InspectedTree {
        key: Some(|node| node % 4),
        ..InspectedTree::new(8)
    };
    let mut root = 0;
    unsafe {
        tree.attach(&raw mut root, 1);
        tree.attach(&raw mut root, 5);
        tree.attach_recursive(&raw mut root, 5);
        tree.detach(&raw mut root, 5);
        tree.detach_recursive(&raw mut root, 5);
        assert_eq!(root, 1);
        assert_eq!(tree.storage[root].size, 1);
        assert_eq!(tree.storage[5], common::TreeNode::default());
        assert_eq!(tree.get_next(root), 0);
        assert_eq!(tree.get_previous(root), 0);
    }
}

#[test]
fn iterative_core_entry_points_support_empty_roots() {
    let mut tree = InspectedTree::new(1);
    let mut root = 0;
    unsafe {
        tree.detach_recursive(&raw mut root, 1);
        tree.detach_core(&raw mut root, 1);
        tree.attach_core(&raw mut root, 1);
        assert_eq!(root, 1);
        assert_eq!(tree.storage[1].size, 1);
        tree.detach_core(&raw mut root, 1);
        assert_eq!(root, 0);
    }
}

#[test]
fn removing_every_node_except_the_original_left_spine_stays_balanced() {
    const COUNT: usize = 4096;
    let mut tree = TestTree::new(COUNT);
    let mut root = 0;
    for node in 1..=COUNT {
        unsafe { tree.attach(&raw mut root, node) };
    }
    let mut keep = vec![false; COUNT + 1];
    let mut current = root;
    while current != 0 {
        keep[current] = true;
        current = tree.nodes[current].left;
    }
    let mut recursive = TestTree {
        nodes: tree.nodes.clone(),
    };
    let mut recursive_root = root;
    let mut count = COUNT;
    for node in (1..=COUNT).rev().filter(|&node| !keep[node]) {
        unsafe {
            tree.detach(&raw mut root, node);
            recursive.detach_recursive(&raw mut recursive_root, node);
        }
        count -= 1;
        assert_balanced(&tree, root, count);
    }
    assert_eq!(recursive_root, root);
    assert_eq!(recursive.nodes, tree.nodes);
}
