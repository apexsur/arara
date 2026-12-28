//! The lines that join a tree's rows, read as text, and how trees share
//! the rows of a page.
use super::{Guide, guides, share};

/// The tree of `depths` as text, each row named after its place.
fn drawn(depths: &[usize]) -> Vec<String> {
	let rows = guides(depths).into_iter().enumerate();
	rows
		.map(|(i, guide)| format!("{}{i}", guide.text()))
		.collect()
}

#[test]
fn one_program_hangs_from_the_shell() {
	assert_eq!(drawn(&[1]), ["\u{2514}\u{2500} 0"]);
	assert_eq!(drawn(&[]), [""; 0]);
}

#[test]
fn a_tree_is_joined_as_pstree_joins_it() {
	// tmux with two panes, the first running vim, beside a build.
	assert_eq!(
		drawn(&[1, 2, 3, 2, 1, 2]),
		[
			"├─ 0", //
			"│  ├─ 1",
			"│  │  └─ 2",
			"│  └─ 3",
			"└─ 4",
			"   └─ 5",
		]
	);
}

#[test]
fn a_line_ends_with_the_last_of_its_branch_not_the_last_of_the_tree() {
	// Level 2 stops at row 1; row 3 starts a level 2 of its own.
	assert_eq!(drawn(&[1, 2, 1, 2]), ["├─ 0", "│  └─ 1", "└─ 2", "   └─ 3"]);
}

#[test]
fn levels_that_were_skipped_are_left_open() {
	// A cut or clamped tree may jump levels; nothing passes there.
	assert_eq!(drawn(&[1, 3, 1]), ["├─ 0", "│     └─ 1", "└─ 2"]);
	assert_eq!(drawn(&[0]), drawn(&[1]), "no row is above the first level");
}

#[test]
fn every_line_down_is_met_by_a_row_that_ends_it() {
	// Whatever the tree, a line that leaves a row downwards goes on in the
	// next one, and nothing goes on after the last.
	let mut state = 0x2545_f491_4f6c_dd1du64;
	let mut random = |below: usize| {
		state ^= state << 13;
		state ^= state >> 7;
		state ^= state << 17;
		(state % below as u64) as usize
	};
	for _ in 0..500 {
		let mut depths = vec![1];
		for _ in 0..random(30) {
			let deepest = depths[depths.len() - 1] + 1;
			depths.push(1 + random(deepest));
		}
		let guides = guides(&depths);
		let leaves = |guide: &Guide| -> Vec<usize> {
			let mut levels: Vec<usize> = (guide.passing.iter().enumerate())
				.filter_map(|(level, passes)| passes.then_some(level))
				.collect();
			levels.extend((!guide.last).then_some(guide.passing.len()));
			levels
		};
		for (row, pair) in guides.windows(2).enumerate() {
			let (above, below) = (leaves(&pair[0]), &pair[1]);
			for level in above {
				let met = below.passing.get(level) == Some(&true) || below.passing.len() == level;
				assert!(met, "{depths:?}: row {row}, level {level}");
			}
		}
		assert_eq!(leaves(&guides[guides.len() - 1]), [], "{depths:?}");
	}
}

#[test]
fn trees_that_fit_keep_all_their_rows() {
	assert_eq!(share(&[3, 1, 2], 6), 3);
	assert_eq!(share(&[3, 1, 2], 100), 3);
	assert_eq!(share(&[], 5), 0);
	assert_eq!(share(&[0, 0], 0), 0);
}

#[test]
fn only_the_largest_trees_give_rows_up() {
	// A build with hundreds beside a shell with two.
	assert_eq!(share(&[300, 2], 10), 8);
	assert_eq!(share(&[300, 2, 300], 10), 4);
	assert_eq!(share(&[5, 5], 9), 4, "never more than there is room for");
	assert_eq!(share(&[5, 5], 1), 0);
}

/// How deep a row stands, read back from its guide in text.
fn depth_of(text: &str) -> usize {
	text.chars().take_while(|c| "│├└─ ".contains(*c)).count() / 3
}

#[test]
fn the_text_gives_back_how_deep_each_row_is() {
	let depths = [1, 2, 3, 4, 4, 2, 3, 1, 1, 2];
	let read: Vec<usize> = drawn(&depths).iter().map(|row| depth_of(row)).collect();
	assert_eq!(read, depths);
	// Every level is as wide, so that names line up in the report.
	for (row, depth) in drawn(&depths).iter().zip(depths) {
		let guide = row.trim_end_matches(char::is_numeric);
		assert_eq!(guide.chars().count(), 3 * depth, "{row:?}");
	}
}

#[test]
fn the_rows_shared_out_are_the_most_that_fit() {
	for sizes in [&[1, 2, 3][..], &[9, 9], &[0, 40, 1], &[7], &[3, 3, 3, 30]] {
		let taken = |most: usize| sizes.iter().map(|&size| size.min(most)).sum::<usize>();
		for room in 0..60 {
			let most = share(sizes, room);
			assert!(taken(most) <= room, "{sizes:?} in {room}");
			let more_would_fit = taken(most + 1) > taken(most) && taken(most + 1) <= room;
			assert!(!more_would_fit, "{sizes:?} in {room}: {most}");
		}
	}
}
