//! Laying a tree of programs out in rows: the lines that join each row to
//! the one it hangs from, and how many rows each tree gets of a page.

/// The lines beside one row of a tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Guide {
	/// For each level above the row's own, from the outermost, whether a
	/// line passes the row there on its way to a later one.
	pub passing: Vec<bool>,
	/// Whether the row is the last on its branch, so its line ends here.
	pub last: bool,
}

impl Guide {
	/// The guide drawn in text, before the row's own.
	pub(crate) fn text(&self) -> String {
		let passing = self.passing.iter();
		let mut text: String = passing
			.map(|&passes| if passes { "\u{2502}  " } else { "   " })
			.collect();
		text.push_str(if self.last {
			"\u{2514}\u{2500} "
		} else {
			"\u{251c}\u{2500} "
		});
		text
	}
}

/// The guide of each row, given how deep each is, 1 for the outermost, in
/// the order a tree lists them.
pub(crate) fn guides(depths: &[usize]) -> Vec<Guide> {
	// Whether a later row, seen from the end, continues each level.
	let mut continues: Vec<bool> = Vec::new();
	let mut guides: Vec<Guide> = Vec::with_capacity(depths.len());
	for &depth in depths.iter().rev() {
		let level = depth.max(1) - 1;
		continues.resize(level + 1, false);
		guides.push(Guide {
			passing: continues[..level].to_vec(),
			last: !continues[level],
		});
		continues[level] = true;
	}
	guides.reverse();
	guides
}

/// The most rows each of several trees may have, so that together they fit
/// in `room`; small trees keep all of theirs.
pub(crate) fn share(sizes: &[usize], room: usize) -> usize {
	let largest = sizes.iter().copied().max().unwrap_or(0);
	let fits = |most: &usize| sizes.iter().map(|size| size.min(most)).sum::<usize>() <= room;
	(0..=largest).rev().find(fits).unwrap_or(0)
}

#[cfg(test)]
#[path = "process_tree_tests.rs"]
mod tests;
