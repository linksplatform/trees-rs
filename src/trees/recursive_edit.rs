use super::RecursiveSizeBalancedTree;
use super::balance::{EditError, Side, direction, replacement_side, rotate_if_needed};
use platform_num::LinkReference;

unsafe fn maintain<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    heavy: Side,
) -> T {
    unsafe {
        let Some(root) = rotate_if_needed(tree, root, heavy, None) else {
            return root;
        };
        for side in [Side::Left, Side::Right] {
            let child = maintain(tree, side.get(tree, root), side);
            side.set(tree, root, child);
        }
        let root = maintain(tree, root, Side::Right);
        maintain(tree, root, Side::Left)
    }
}

pub(super) unsafe fn attach<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    node: T,
    remaining: usize,
) -> Result<T, EditError> {
    unsafe {
        if root == T::from_byte(0) {
            tree.set_size(node, T::from_byte(1));
            return Ok(node);
        }
        if remaining == 0 {
            return Err(EditError::OverlongPath);
        }
        let side = direction(tree, node, root).ok_or(EditError::Unchanged)?;
        let child = attach(tree, side.get(tree, root), node, remaining - 1)?;
        side.set(tree, root, child);
        tree.inc_size(root);
        Ok(maintain(tree, root, side))
    }
}

pub(super) unsafe fn detach<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    node: T,
    remaining: usize,
) -> Result<T, EditError> {
    unsafe {
        let zero = T::from_byte(0);
        if root == zero {
            return Err(EditError::Unchanged);
        }
        if remaining == 0 {
            return Err(EditError::OverlongPath);
        }
        if let Some(side) = direction(tree, node, root) {
            let child = detach(tree, side.get(tree, root), node, remaining - 1)?;
            return Ok(after_remove(tree, root, side, child));
        }
        if root != node {
            return Err(EditError::Unchanged);
        }
        let left = tree.get_left(node);
        let right = tree.get_right(node);
        let updated = if left == zero {
            right
        } else if right == zero {
            left
        } else {
            let side = replacement_side(tree, left, right);
            let (child, replacement) =
                remove_extreme(tree, side.get(tree, node), side.opposite(), remaining - 1)?;
            side.set(tree, replacement, child);
            side.opposite()
                .set(tree, replacement, side.opposite().get(tree, node));
            tree.set_size(replacement, tree.get_size(node) - T::from_byte(1));
            maintain(tree, replacement, side.opposite())
        };
        tree.clear_node(node);
        Ok(updated)
    }
}

unsafe fn remove_extreme<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    side: Side,
    remaining: usize,
) -> Result<(T, T), EditError> {
    unsafe {
        if remaining == 0 {
            return Err(EditError::OverlongPath);
        }
        let child = side.get(tree, root);
        if child == T::from_byte(0) {
            Ok((side.opposite().get(tree, root), root))
        } else {
            let (updated, replacement) = remove_extreme(tree, child, side, remaining - 1)?;
            Ok((after_remove(tree, root, side, updated), replacement))
        }
    }
}

unsafe fn after_remove<T: LinkReference>(
    tree: &mut (impl RecursiveSizeBalancedTree<T> + ?Sized),
    root: T,
    side: Side,
    child: T,
) -> T {
    unsafe {
        side.set(tree, root, child);
        tree.dec_size(root);
        maintain(tree, root, side.opposite())
    }
}
