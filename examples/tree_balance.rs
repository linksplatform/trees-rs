//! Reproduce the size-balanced tree insertion and deletion regressions.

#[path = "../tests/common/mod.rs"]
mod common;

use common::TestTree;
use platform_trees::IterativeSizeBalancedTree;

fn inspect(tree: &TestTree, root: usize) -> (usize, Option<usize>) {
    if root == 0 {
        return (0, None);
    }
    let left = tree.nodes[root].left;
    let right = tree.nodes[root].right;
    let size = |node: usize| tree.nodes[node].size;
    let violates = |heavy: usize, light: usize| {
        size(tree.nodes[heavy].left).max(size(tree.nodes[heavy].right)) > size(light)
    };
    let (left_height, left_violation) = inspect(tree, left);
    let (right_height, right_violation) = inspect(tree, right);
    let violation = if violates(left, right) || violates(right, left) {
        Some(root)
    } else {
        left_violation.or(right_violation)
    };
    (1 + left_height.max(right_height), violation)
}

fn hot_cold(verbose: bool) {
    const HALF: usize = 2048;
    let mut tree = TestTree::new(2 * HALF);
    let mut root = 0;
    let mut first_violation = None;

    for (index, node) in (1..=HALF).flat_map(|key| [key, key + HALF]).enumerate() {
        unsafe { tree.attach(&raw mut root, node) };
        let (height, violation) = inspect(&tree, root);
        if verbose {
            println!(
                "attach {node:4} | root {root:4} | height {height:2} | violation {violation:?}"
            );
        }
        if first_violation.is_none() {
            first_violation = violation.map(|bad| (index + 1, node, bad));
        }
    }
    let (height, violation) = inspect(&tree, root);
    println!("First violation (operation, inserted key, violating node) {first_violation:?}");
    println!(
        "Final height {height} for {} keys | violation {violation:?}",
        2 * HALF
    );
}

fn detach_from_complete(verbose: bool) {
    let (mut tree, mut root) = TestTree::complete(5);
    let mut first_violation = None;
    for node in common::LEGACY_DELETE_ORDER {
        unsafe { tree.detach(&raw mut root, node) };
        let (height, violation) = inspect(&tree, root);
        if verbose {
            println!(
                "detach {node:4} | root {root:4} | height {height:2} | violation {violation:?}"
            );
        }
        if first_violation.is_none() {
            first_violation = violation.map(|bad| (node, bad));
        }
    }
    println!(
        "First violation deleting from a complete tree (removed key, violating node) {first_violation:?}"
    );
}

fn main() {
    let verbose = std::env::args().any(|arg| arg == "--verbose");
    hot_cold(verbose);
    detach_from_complete(verbose);
}
