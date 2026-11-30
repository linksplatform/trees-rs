//! Measure the public tree and list operations with the same storage fixtures.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{TestAbsoluteList, TestRelativeList, TestTree};
use platform_trees::{
    AbsoluteCircularLinkedList, AbsoluteLinkedList, IterativeSizeBalancedTree,
    RecursiveSizeBalancedTree, RelativeCircularLinkedList, RelativeLinkedList,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct MeasuredAllocator;
static ALLOCATED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for MeasuredAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
    }
}

#[global_allocator]
static ALLOCATOR: MeasuredAllocator = MeasuredAllocator;

#[derive(Debug)]
struct Sample {
    update: u128,
    search: u128,
    allocated: usize,
    storage: usize,
}

fn tree_run(keys: &[usize], recursive: bool) -> Sample {
    let mut tree = TestTree::new(keys.len());
    let storage = size_of_val(&*tree.nodes) + size_of::<TestTree>() + size_of::<usize>();
    let mut root = 0;
    let bytes_before = ALLOCATED.load(Relaxed);
    let start = Instant::now();
    unsafe {
        for &node in keys {
            if recursive {
                tree.attach_recursive(&raw mut root, black_box(node));
            } else {
                tree.attach(&raw mut root, black_box(node));
            }
        }
    }
    let attach = start.elapsed();
    let start = Instant::now();
    for &node in keys {
        assert!(unsafe { tree.contains(black_box(node), root) });
    }
    let search = start.elapsed();

    let start = Instant::now();
    unsafe {
        for &node in keys {
            if recursive {
                tree.detach_recursive(&raw mut root, black_box(node));
            } else {
                tree.detach(&raw mut root, black_box(node));
            }
        }
    }
    let detach = start.elapsed();
    assert_eq!(black_box(root), 0);
    Sample {
        update: (attach + detach).as_nanos(),
        search: search.as_nanos(),
        allocated: ALLOCATED.load(Relaxed) - bytes_before,
        storage,
    }
}

fn absolute_run(keys: &[usize]) -> Sample {
    let mut list = TestAbsoluteList::new(keys.len());
    let storage = size_of_val(&*list.nodes) + size_of::<TestAbsoluteList>();
    let bytes_before = ALLOCATED.load(Relaxed);
    let start = Instant::now();
    for &node in keys {
        list.attach_as_last(black_box(node));
    }
    for &node in keys {
        list.detach(black_box(node));
    }
    let update = start.elapsed().as_nanos();
    assert_eq!(black_box(list.get_size()), 0);
    Sample {
        update,
        search: 0,
        allocated: ALLOCATED.load(Relaxed) - bytes_before,
        storage,
    }
}

fn relative_run(keys: &[usize]) -> Sample {
    let mut list = TestRelativeList::new(keys.len());
    let head = black_box(0);
    let storage =
        size_of_val(&*list.nodes) + size_of_val(&*list.heads) + size_of::<TestRelativeList>();
    let bytes_before = ALLOCATED.load(Relaxed);
    let start = Instant::now();
    for &node in keys {
        list.attach_as_last(head, black_box(node));
    }
    for &node in keys {
        list.detach(head, black_box(node));
    }
    let update = start.elapsed().as_nanos();
    assert_eq!(black_box(list.get_size(head)), 0);
    Sample {
        update,
        search: 0,
        allocated: ALLOCATED.load(Relaxed) - bytes_before,
        storage,
    }
}

fn median(mut run: impl FnMut() -> Sample) -> Sample {
    let mut samples: [_; 9] = std::array::from_fn(|_| run());
    samples.sort_unstable_by_key(|sample| sample.update);
    let search = {
        let mut searches = samples.each_ref().map(|sample| sample.search);
        searches.sort_unstable();
        searches[4]
    };
    let allocated = samples.iter().map(|sample| sample.allocated).max().unwrap();
    let [_, _, _, _, middle, ..] = samples;
    Sample {
        search,
        allocated,
        ..middle
    }
}

fn report(order: &str, keys: &[usize]) {
    let count = keys.len();
    let recursive = median(|| tree_run(keys, true));
    let baseline = recursive.update.max(1);
    for (variant, sample) in [
        ("Recursive SBT", recursive),
        ("Iterative SBT", median(|| tree_run(keys, false))),
        ("Absolute circular list", median(|| absolute_run(keys))),
        ("Relative circular list", median(|| relative_run(keys))),
    ] {
        let relative = sample.update * 1000 / baseline;
        let search = if sample.search == 0 {
            "—".to_owned()
        } else {
            format!("{}", sample.search / count as u128)
        };
        println!(
            "| {count} | {order} | {variant} | {} | {}.{:03}× | {search} | {} | {} |",
            sample.update / (2 * count as u128),
            relative / 1000,
            relative % 1000,
            sample.storage,
            sample.allocated
        );
    }
}

fn main() {
    let small = std::env::args().any(|arg| arg == "--smoke");
    println!(
        "| Nodes | Insertion order | Structure | Update ns/op | Relative | Search ns/op | Storage B | Update/search heap B |"
    );
    println!("| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |");
    for count in if small { [32, 64] } else { [1_000, 10_000] } {
        let mut keys: Vec<_> = (1..=count).collect();
        report("Ascending", &keys);
        keys.reverse();
        report("Descending", &keys);
        let mut state = 423_478usize;
        for last in (1..count).rev() {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            keys.swap(last, state % (last + 1));
        }
        report("Shuffled", &keys);
        let half = count / 2;
        let keys: Vec<_> = (1..=half).flat_map(|key| [key, half + key]).collect();
        report("Hot/cold", &keys);
    }
}
