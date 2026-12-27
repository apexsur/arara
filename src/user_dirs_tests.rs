//! Which of a directory's two names is used: the new one where it exists,
//! else the old one, for every user directory of every platform.
use super::{
	pkg,
	scratch_tests::Scratch,
	user_dirs::{CACHE, IOS_LIBRARY, IOS_SUPPORT, Names, STATE, USER, rename_old},
};
use std::{
	fs,
	path::{Path, PathBuf},
};

/// How a directory is found from the folder its two names are in.
type Find = fn(&Path) -> PathBuf;

/// Every user directory: its two names under a folder, and the function that
/// finds it there.
const EVERY: [(&str, &str, Find); 7] = [
	("arara", "poopterm", |base| USER.inside(base)),
	("arara-state", "poopterm-state", |base| STATE.inside(base)),
	("arara-cache", "poopterm-cache", |base| CACHE.inside(base)),
	("Arara", "Poopterm", |base| IOS_SUPPORT.inside(base)),
	("arara", "poopterm", |base| IOS_LIBRARY.inside(base)),
	("Library/arara", "Library/poopterm", |home| {
		pkg::library(home)
	}),
	(
		"Library/arara/packages",
		"Library/poopterm/packages",
		|home| pkg::root(home),
	),
];

#[test]
fn the_new_directory_is_used_once_it_exists() {
	for (new, old, find) in EVERY {
		let base = Scratch::new("dirs", "new");
		fs::create_dir_all(base.join(new)).unwrap();
		assert_eq!(find(&base), base.join(new), "alone");
		fs::create_dir_all(base.join(old)).unwrap();
		assert_eq!(find(&base), base.join(new), "beside {old}");
	}
}

#[test]
fn the_old_directory_is_used_while_there_is_no_new_one() {
	for (_, old, find) in EVERY {
		let base = Scratch::new("dirs", "old");
		fs::create_dir_all(base.join(old)).unwrap();
		assert_eq!(find(&base), base.join(old));
	}
}

#[test]
fn without_either_the_new_one_is_named_and_nothing_is_made() {
	for (new, _, find) in EVERY {
		let base = Scratch::new("dirs", "neither");
		assert_eq!(find(&base), base.join(new));
		assert_eq!(fs::read_dir(&*base).unwrap().count(), 0, "{new}");
	}
}

/// A file of that name is not our directory: writing into it would fail.
#[test]
fn a_file_with_the_new_name_is_passed_over() {
	for (new, old, find) in EVERY {
		let base = Scratch::new("dirs", "file");
		let named = base.join(new.trim_end_matches("/packages"));
		fs::create_dir_all(named.parent().unwrap()).unwrap();
		fs::write(named, b"").unwrap();
		fs::create_dir_all(base.join(old)).unwrap();
		assert_eq!(find(&base), base.join(old));
	}
}

/// Dotfiles are often links into a repository; a link counts as the
/// directory it leads to, and one that leads nowhere does not.
#[cfg(unix)]
#[test]
fn a_link_to_a_directory_counts_and_a_broken_one_does_not() {
	use std::os::unix::fs::symlink;
	let base = Scratch::new("dirs", "links");
	fs::create_dir(base.join("dotfiles")).unwrap();
	symlink(base.join("gone"), base.join("arara")).unwrap();
	symlink(base.join("dotfiles"), base.join("poopterm")).unwrap();
	assert_eq!(USER.inside(&base), base.join("poopterm"));
	fs::remove_file(base.join("arara")).unwrap();
	symlink(base.join("dotfiles"), base.join("arara")).unwrap();
	assert_eq!(USER.inside(&base), base.join("arara"));
}

/// Config, data, state and cache share one folder on macOS and iOS. Choosing
/// must therefore treat them alike: a cache that started afresh under the new
/// name would make that directory exist, and hide the config under the old.
#[test]
fn directories_sharing_a_folder_always_agree() {
	let shared: [Names; 2] = [USER, IOS_LIBRARY];
	for names in shared {
		let base = Scratch::new("dirs", "shared");
		fs::create_dir(base.join("poopterm")).unwrap();
		fs::write(base.join("poopterm/config.toml"), b"theme = \"nord\"\n").unwrap();
		for _ in 0..2 {
			// As a run does: find the directory, then write to it.
			let dir = names.inside(&base);
			fs::create_dir_all(dir.join("cache")).unwrap();
			assert!(dir.join("config.toml").is_file(), "{dir:?}");
		}
		assert!(!base.join("arara").exists());
	}
}

/// Nothing of the user's is moved, copied or rewritten by looking.
#[test]
fn choosing_leaves_the_old_directory_as_it_is() {
	for (_, old, find) in EVERY {
		let base = Scratch::new("dirs", "kept");
		let file = base.join(old).join("nested/file");
		fs::create_dir_all(file.parent().unwrap()).unwrap();
		fs::write(&file, b"mine").unwrap();
		assert_eq!(find(&base), base.join(old));
		assert_eq!(fs::read(&file).unwrap(), b"mine");
		let top = old.split('/').next().unwrap();
		let entries: Vec<_> = fs::read_dir(&*base)
			.unwrap()
			.map(|entry| entry.unwrap().file_name())
			.collect();
		assert_eq!(entries, [top]);
	}
}

/// The config directory of the platform the tests run on is one of the two.
#[cfg(not(target_os = "ios"))]
#[test]
fn this_platforms_directories_carry_one_of_the_names() {
	use super::config;
	for dir in [config::data_dir(), config::state_dir(), config::cache_dir()] {
		let name = dir
			.unwrap()
			.file_name()
			.unwrap()
			.to_str()
			.unwrap()
			.to_owned();
		let base = name.trim_end_matches("-state").trim_end_matches("-cache");
		assert!(["arara", "poopterm"].contains(&base), "{name}");
	}
}

#[test]
fn an_old_directory_is_renamed_with_all_it_holds() {
	for (new, old) in [
		("arara", "poopterm"),
		("arara-state", "poopterm-state"),
		("arara-cache", "poopterm-cache"),
	] {
		let base = Scratch::new("dirs", "rename");
		fs::create_dir_all(base.join(old).join("nested")).unwrap();
		fs::write(base.join(old).join("nested/file"), b"mine").unwrap();
		let moved = rename_old(&base.join(old)).unwrap();
		assert_eq!(moved, Some(base.join(new)));
		assert_eq!(
			fs::read(base.join(new).join("nested/file")).unwrap(),
			b"mine"
		);
		assert!(!base.join(old).exists());
		// Starting again finds the new one, which stays.
		assert_eq!(rename_old(&base.join(new)).unwrap(), None);
		assert!(base.join(new).join("nested/file").is_file());
	}
}

#[test]
fn an_old_directory_never_replaces_what_has_the_new_name() {
	for file in [false, true] {
		let base = Scratch::new("dirs", "taken");
		let (new, old) = (base.join("arara"), base.join("poopterm"));
		fs::create_dir(&old).unwrap();
		fs::write(old.join("config.toml"), b"old").unwrap();
		if file {
			fs::write(&new, b"new").unwrap();
		} else {
			fs::create_dir(&new).unwrap();
		}
		assert_eq!(rename_old(&old).unwrap(), None);
		assert_eq!(fs::read(old.join("config.toml")).unwrap(), b"old");
		assert_eq!(new.is_file(), file);
	}
}

#[test]
fn what_is_no_old_directory_is_not_renamed() {
	let base = Scratch::new("dirs", "not-old");
	fs::write(base.join("poopterm"), b"a file").unwrap();
	fs::create_dir(base.join("other")).unwrap();
	for name in ["poopterm", "other", "missing"] {
		assert_eq!(rename_old(&base.join(name)).unwrap(), None, "{name}");
	}
	assert!(base.join("poopterm").is_file() && base.join("other").is_dir());
	assert!(!base.join("arara").exists());
}

/// Linked dotfiles stay where they are: only the link gets the new name.
#[cfg(unix)]
#[test]
fn a_linked_old_directory_has_its_link_renamed() {
	let base = Scratch::new("dirs", "rename-link");
	fs::create_dir(base.join("dotfiles")).unwrap();
	std::os::unix::fs::symlink("dotfiles", base.join("poopterm")).unwrap();
	let moved = rename_old(&base.join("poopterm")).unwrap();
	assert_eq!(moved, Some(base.join("arara")));
	assert_eq!(
		fs::read_link(base.join("arara")).unwrap(),
		Path::new("dotfiles")
	);
	assert!(base.join("dotfiles").is_dir());
}
