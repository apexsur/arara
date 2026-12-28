//! Tests for the Windows resource file: every entry is read back the way
//! Windows and the linker walk it.
use super::{details, number, resource_file, split_icon};
use crate::scratch_tests::Scratch;
use std::{fs, process::Command};

const ICON: &[u8] = include_bytes!("../assets/icon.windows/arara.ico");

/// One entry of a resource file.
#[derive(Debug, PartialEq)]
struct Entry {
	kind: u16,
	name: u16,
	flags: u16,
	language: u16,
	data: Vec<u8>,
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
	u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
	u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Walks a resource file, checking what holds for every entry.
fn entries(file: &[u8]) -> Vec<Entry> {
	let (mut at, mut found) = (0, Vec::new());
	while at < file.len() {
		assert_eq!(at % 4, 0, "entries start on four bytes");
		let (size, header) = (u32_at(file, at) as usize, u32_at(file, at + 4) as usize);
		assert_eq!(header, 32, "numbered types and names make a fixed header");
		assert_eq!(u16_at(file, at + 8), 0xFFFF, "the type is a number");
		assert_eq!(u16_at(file, at + 12), 0xFFFF, "the name is a number");
		found.push(Entry {
			kind: u16_at(file, at + 10),
			name: u16_at(file, at + 14),
			flags: u16_at(file, at + 20),
			language: u16_at(file, at + 22),
			data: file[at + header..at + header + size].to_vec(),
		});
		at += (header + size).next_multiple_of(4);
	}
	assert_eq!(at, file.len(), "the last entry is padded too");
	found
}

/// An icon file holding `images`, each `(width byte, bytes)`.
fn icon_file(images: &[(u8, &[u8])]) -> Vec<u8> {
	let mut file = vec![0, 0, 1, 0, images.len() as u8, 0];
	let mut at = 6 + 16 * images.len();
	for (size, bytes) in images {
		file.extend([*size, *size, 0, 0, 1, 0, 32, 0]);
		file.extend((bytes.len() as u32).to_le_bytes());
		file.extend((at as u32).to_le_bytes());
		at += bytes.len();
	}
	images.iter().for_each(|(_, bytes)| file.extend(*bytes));
	file
}

/// A version block: its key, value and children.
struct Block {
	key: String,
	text: bool,
	value: Vec<u8>,
	children: Vec<Block>,
}

/// Reads the block at the start of `bytes`, and how long it is.
fn block(bytes: &[u8]) -> (Block, usize) {
	let (length, value) = (u16_at(bytes, 0) as usize, u16_at(bytes, 2) as usize);
	let text = u16_at(bytes, 4) == 1;
	let units: Vec<u16> = (6..length)
		.step_by(2)
		.map(|at| u16_at(bytes, at))
		.take_while(|&unit| unit != 0)
		.collect();
	let start = (6 + 2 * units.len() + 2).next_multiple_of(4);
	// A text value's length is in characters, another's in bytes.
	let end = start + if text { 2 * value } else { value };
	let value = bytes.get(start..end).unwrap_or_default().to_vec();
	let (mut at, mut children) = (end.next_multiple_of(4), Vec::new());
	while at < length {
		let (child, size) = block(&bytes[at..length]);
		children.push(child);
		at += size.next_multiple_of(4);
	}
	let key = String::from_utf16(&units).unwrap();
	(
		Block {
			key,
			text,
			value,
			children,
		},
		length,
	)
}

fn text(value: &[u8]) -> String {
	let units: Vec<u16> = value.chunks(2).map(|unit| u16_at(unit, 0)).collect();
	let (end, text) = units.split_last().unwrap();
	assert_eq!(*end, 0, "text values end with a NUL");
	String::from_utf16(text).unwrap()
}

#[test]
fn a_resource_file_opens_with_the_empty_entry_that_marks_32_bit_resources() {
	let file = resource_file(ICON, "26.12.5").unwrap();
	let mut marker = vec![0; 32];
	marker[4] = 32;
	marker[8..16].copy_from_slice(&[0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0]);
	assert_eq!(file[..32], marker);
}

#[test]
fn it_holds_each_image_then_the_group_and_the_version() {
	let file = resource_file(&icon_file(&[(16, b"small"), (0, b"large!!")]), "1.2.3").unwrap();
	let found = entries(&file);
	let kinds: Vec<_> = found.iter().map(|e| (e.kind, e.name)).collect();
	// The marker, two RT_ICON, one RT_GROUP_ICON and one RT_VERSION.
	assert_eq!(kinds, [(0, 0), (3, 1), (3, 2), (14, 1), (16, 1)]);
	assert_eq!(found[1].data, b"small");
	assert_eq!(found[2].data, b"large!!");
	assert!(found[1..].iter().all(|e| e.language == 0x409));
	let flags: Vec<_> = found[1..].iter().map(|e| e.flags).collect();
	assert_eq!(flags, [0x1010, 0x1010, 0x1030, 0x30], "as rc.exe sets them");
}

#[test]
fn the_group_names_images_by_number_where_the_file_had_offsets() {
	let file = icon_file(&[(16, b"small"), (0, b"large!!")]);
	let (group, images) = split_icon(&file).unwrap();
	assert_eq!(images, [&b"small"[..], b"large!!"]);
	let mut expected = vec![0, 0, 1, 0, 2, 0];
	expected.extend([16, 16, 0, 0, 1, 0, 32, 0, 5, 0, 0, 0, 1, 0]);
	expected.extend([0, 0, 0, 0, 1, 0, 32, 0, 7, 0, 0, 0, 2, 0]);
	assert_eq!(group, expected);
}

#[test]
fn a_broken_icon_file_is_refused_not_cut_short() {
	let whole = icon_file(&[(16, b"small"), (32, b"larger")]);
	assert!(split_icon(&whole).is_some());
	for end in 0..whole.len() {
		assert!(split_icon(&whole[..end]).is_none(), "cut to {end} bytes");
	}
	let mut cursor = whole.clone();
	cursor[2] = 2;
	assert!(split_icon(&cursor).is_none(), "a cursor is not an icon");
	assert!(split_icon(&icon_file(&[])).is_none(), "no image to show");
	let mut far = whole;
	far[18..22].copy_from_slice(&u32::MAX.to_le_bytes());
	assert!(split_icon(&far).is_none(), "an offset past the end");
}

#[test]
fn the_shipped_icon_has_the_sizes_windows_asks_for() {
	let (_, images) = split_icon(ICON).unwrap();
	// 100, 125, 150, 200 and 250% of a small icon, the larger list views,
	// and the size Explorer scales every other from.
	let sizes = [16, 20, 24, 32, 40, 48, 64, 256];
	assert_eq!(images.len(), sizes.len());
	for ((image, size), entry) in images.iter().zip(sizes).zip(ICON[6..].chunks(16)) {
		assert_eq!(entry[0] as u32, size % 256, "the directory says {size}");
		if size == 256 {
			assert!(image.starts_with(b"\x89PNG"));
			assert_eq!(image[16..24], [0, 0, 1, 0, 0, 0, 1, 0]);
			continue;
		}
		// Older readers know only bitmaps this small: a 40-byte header, and
		// the height counted twice, for the colors and for the mask.
		assert_eq!((u32_at(image, 0), u32_at(image, 4)), (40, size));
		assert_eq!((u32_at(image, 8), u16_at(image, 14)), (2 * size, 32));
		let mask = size.div_ceil(32) * 4 * size;
		assert_eq!(image.len() as u32, 40 + size * size * 4 + mask);
	}
}

#[test]
fn a_version_becomes_four_numbers() {
	assert_eq!(number("26.12.5"), Some([26, 12, 5, 0]));
	assert_eq!(number("65535.0.0"), Some([65535, 0, 0, 0]));
	for wrong in [
		"",
		"26",
		"26.12",
		"26.12.",
		"26.12.x",
		"65536.0.0",
		"1.2.3.4.5",
		"26.12.5-rc1",
	] {
		assert_eq!(number(wrong), None, "{wrong:?}");
	}
	assert!(resource_file(ICON, "nightly").is_none());
}

#[test]
fn the_fixed_details_carry_the_version_for_programs_that_compare_it() {
	let bytes = details("26.12.5").unwrap();
	let (root, length) = block(&bytes);
	assert_eq!(
		(root.key.as_str(), length),
		("VS_VERSION_INFO", bytes.len())
	);
	assert!(!root.text);
	let fixed: Vec<u32> = root.value.chunks(4).map(|word| u32_at(word, 0)).collect();
	let (high, low) = (26 << 16 | 12, 5 << 16);
	// Signature, structure version, file and product version, the flags and
	// their mask, NT with a Windows interface, an application, no date.
	let expected = [
		0xFEEF_04BD,
		0x1_0000,
		high,
		low,
		high,
		low,
		0x3F,
		0,
		0x4_0004,
		1,
		0,
		0,
		0,
	];
	assert_eq!(fixed, expected);
}

#[test]
fn the_named_details_are_what_explorer_and_the_task_manager_show() {
	let bytes = details("26.12.5").unwrap();
	let (root, _) = block(&bytes);
	let [strings, variables] = &root.children[..] else {
		panic!("strings and variables");
	};
	assert_eq!(strings.key, "StringFileInfo");
	let [table] = &strings.children[..] else {
		panic!("one language");
	};
	assert_eq!(table.key, "040904B0", "US English in UTF-16");
	let named: Vec<_> = table
		.children
		.iter()
		.map(|c| (c.key.as_str(), text(&c.value)))
		.collect();
	let expected = [
		("CompanyName", "apexsur"),
		("FileDescription", "Arara"),
		("FileVersion", "26.12.5"),
		("InternalName", "ara"),
		("LegalCopyright", "Licensed under AGPL-3.0-or-later"),
		("OriginalFilename", "ara.exe"),
		("ProductName", "Arara"),
		("ProductVersion", "26.12.5"),
	];
	assert_eq!(named, expected.map(|(key, value)| (key, value.to_owned())));
	assert!(table.children.iter().all(|child| child.text));
	// Which table to read: the language and code page of the key above.
	assert_eq!(variables.key, "VarFileInfo");
	let translation = &variables.children[0];
	assert_eq!(translation.key, "Translation");
	assert_eq!(translation.value, [0x09, 0x04, 0xB0, 0x04]);
}

#[test]
fn the_build_is_given_todays_icon_and_version() {
	let found = entries(&resource_file(ICON, env!("CARGO_PKG_VERSION")).unwrap());
	assert_eq!(found.len(), 1 + 8 + 2);
	let version = found.last().unwrap();
	assert_eq!(version.data, details(env!("CARGO_PKG_VERSION")).unwrap());
}

/// The colors of an icon's bitmap, top row first and red before blue, as
/// image files have them.
fn colors(bitmap: &[u8], size: usize) -> Vec<u8> {
	let rows = bitmap[40..40 + size * size * 4].chunks(size * 4).rev();
	rows
		.flat_map(|row| row.chunks(4))
		.flat_map(|pixel| [pixel[2], pixel[1], pixel[0], pixel[3]])
		.collect()
}

#[test]
fn the_icon_is_the_artwork_linux_installs() {
	// New artwork changes both, or Windows keeps showing the old one.
	let (_, images) = split_icon(ICON).unwrap();
	let linux: [(usize, usize, &[u8]); 5] = [
		(0, 16, include_bytes!("../assets/icon.linux/16.png")),
		(3, 32, include_bytes!("../assets/icon.linux/32.png")),
		(5, 48, include_bytes!("../assets/icon.linux/48.png")),
		(6, 64, include_bytes!("../assets/icon.linux/64.png")),
		(7, 256, include_bytes!("../assets/icon.linux/256.png")),
	];
	let decode = |png: &[u8]| {
		image::load_from_memory(png)
			.unwrap()
			.into_rgba8()
			.into_raw()
	};
	for (index, size, png) in linux {
		let ours = if size == 256 {
			decode(images[index])
		} else {
			colors(images[index], size)
		};
		assert_eq!(ours.len(), size * size * 4, "{size}");
		assert!(
			ours == decode(png),
			"the {size} pixel icon is another picture"
		);
	}
}

#[test]
fn a_bitmaps_mask_hides_only_what_is_clear() {
	// What draws an icon without using its alpha: a set bit is not drawn.
	let (_, images) = split_icon(ICON).unwrap();
	for (image, size) in images.iter().zip([16usize, 20, 24, 32, 40, 48, 64]) {
		let (stride, colors) = (size.div_ceil(32) * 4, 40 + size * size * 4);
		for y in 0..size {
			for x in 0..size {
				let hidden = image[colors + y * stride + x / 8] >> (7 - x % 8) & 1 == 1;
				let alpha = image[40 + (y * size + x) * 4 + 3];
				assert_eq!(hidden, alpha == 0, "{size}: column {x}, row {y} from below");
			}
		}
	}
}

#[test]
fn entries_of_every_length_stay_on_four_bytes() {
	let bytes: Vec<u8> = (1..=9).collect();
	for (small, large) in (0..=9).flat_map(|a| (0..=9).map(move |b| (a, b))) {
		let file = icon_file(&[(16, &bytes[..small]), (32, &bytes[..large])]);
		// `entries` checks where each one starts and that the last is padded.
		let found = entries(&resource_file(&file, "1.2.3").unwrap());
		assert_eq!(found[1].data, bytes[..small]);
		assert_eq!(found[2].data, bytes[..large]);
		assert_eq!(found.len(), 5);
	}
}

#[test]
fn versions_of_every_length_read_back() {
	// Each length moves the padding of everything after it.
	for version in ["1.2.3", "26.1.0", "26.12.5", "26.12.10", "2026.12.100"] {
		let bytes = details(version).unwrap();
		assert_eq!(bytes.len() % 2, 0);
		let (root, length) = block(&bytes);
		assert_eq!(length, bytes.len(), "{version}");
		let table = &root.children[0].children[0];
		assert_eq!(table.children.len(), 8, "{version}");
		for index in [2, 7] {
			assert_eq!(text(&table.children[index].value), version);
		}
		assert_eq!(root.children[1].children[0].key, "Translation");
	}
}

/// What `resource_file` writes, for a resource compiler.
const SOURCE: &str = r#"
1 ICON "arara.ico"
1 VERSIONINFO
FILEVERSION 26,12,5,0
PRODUCTVERSION 26,12,5,0
FILEFLAGSMASK 0x3F
FILEFLAGS 0
FILEOS 0x40004
FILETYPE 1
FILESUBTYPE 0
BEGIN
	BLOCK "StringFileInfo"
	BEGIN
		BLOCK "040904B0"
		BEGIN
			VALUE "CompanyName", "apexsur"
			VALUE "FileDescription", "Arara"
			VALUE "FileVersion", "26.12.5"
			VALUE "InternalName", "ara"
			VALUE "LegalCopyright", "Licensed under AGPL-3.0-or-later"
			VALUE "OriginalFilename", "ara.exe"
			VALUE "ProductName", "Arara"
			VALUE "ProductVersion", "26.12.5"
		END
	END
	BLOCK "VarFileInfo"
	BEGIN
		VALUE "Translation", 0x409, 1200
	END
END
"#;

#[test]
fn llvms_resource_compiler_writes_the_same_file() {
	let folder = Scratch::new("windows-resources", "llvm-rc");
	fs::write(folder.join("arara.ico"), ICON).unwrap();
	fs::write(folder.join("arara.rc"), SOURCE).unwrap();
	let compiled = Command::new("llvm-rc")
		.args(["/fo", "arara.res", "arara.rc"])
		.current_dir(&*folder)
		.output();
	let Ok(compiled) = compiled else {
		return eprintln!("skipped: llvm-rc is not installed");
	};
	assert!(compiled.status.success(), "{compiled:?}");
	let theirs = fs::read(folder.join("arara.res")).unwrap();
	let ours = resource_file(ICON, "26.12.5").unwrap();
	assert!(ours == theirs, "llvm-rc's file differs");
}

/// The test program is linked with the resources `ara.exe` gets, so
/// these ask Windows itself.
#[cfg(windows)]
mod on_windows {
	use super::*;
	use winit::{
		dpi::PhysicalSize,
		platform::windows::IconExtWindows,
		window::{Icon, Window},
	};

	#[test]
	fn windows_loads_the_icon_at_every_size() {
		assert!(Icon::from_resource(1, None).is_ok());
		for size in [16, 20, 24, 32, 40, 48, 64, 256] {
			let size = PhysicalSize::new(size, size);
			assert!(Icon::from_resource(1, Some(size)).is_ok(), "{size:?}");
		}
	}

	#[test]
	fn windows_open_with_it() {
		assert!(Window::default_attributes().window_icon.is_none());
		let attributes = crate::platform::identify(Window::default_attributes());
		assert!(attributes.window_icon.is_some());
	}

	#[test]
	fn windows_reads_the_details() {
		let program = std::env::current_exe().unwrap();
		let script = "$v = (Get-Item -LiteralPath $env:PROGRAM).VersionInfo; \
			$v.FileDescription, $v.CompanyName, $v.ProductVersion, $v.FileVersionRaw -join '|'";
		let told = Command::new("powershell")
			.args(["-NoProfile", "-NonInteractive", "-Command", script])
			.env("PROGRAM", program)
			.output()
			.unwrap();
		let version = env!("CARGO_PKG_VERSION");
		assert_eq!(
			String::from_utf8_lossy(&told.stdout).trim(),
			format!("Arara|apexsur|{version}|{version}.0"),
			"{told:?}"
		);
	}
}
