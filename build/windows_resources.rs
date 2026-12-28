//! The resources of `ara.exe`: its icon and version details, written as
//! the compiled resource file (`.res`) the linker takes, so no resource
//! compiler is needed. Shared by `build.rs`, and compiled into the test
//! build. Formats: Microsoft's "Resource File Formats" and `VS_VERSIONINFO`.

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
/// The language of the entries and their text: US English.
const LANGUAGE: u16 = 0x409;
/// The text's code page: UTF-16.
const UTF_16: u16 = 1200;

/// The resource file for the icon file `icon` and `version`, or `None` if
/// either cannot be read. The icon and the version details are number 1.
pub(crate) fn resource_file(icon: &[u8], version: &str) -> Option<Vec<u8>> {
	let (group, images) = split_icon(icon)?;
	let mut file = Vec::new();
	// The empty entry that tells this format from the 16-bit one.
	entry(&mut file, 0, 0, 0, 0, &[]);
	for (number, image) in (1..).zip(images) {
		entry(&mut file, RT_ICON, number, 0x1010, LANGUAGE, image);
	}
	entry(&mut file, RT_GROUP_ICON, 1, 0x1030, LANGUAGE, &group);
	entry(&mut file, RT_VERSION, 1, 0x30, LANGUAGE, &details(version)?);
	Some(file)
}

/// Appends one entry whose type and name are numbers.
fn entry(file: &mut Vec<u8>, kind: u16, name: u16, flags: u16, language: u16, data: &[u8]) {
	file.extend((data.len() as u32).to_le_bytes());
	// The header's length, the names, and versions nothing reads.
	let header = [
		32, 0, 0xFFFF, kind, 0xFFFF, name, 0, 0, flags, language, 0, 0, 0, 0,
	];
	file.extend(header.into_iter().flat_map(u16::to_le_bytes));
	file.extend(data);
	file.resize(file.len().next_multiple_of(4), 0);
}

/// Splits an icon file into the directory a resource has, which names its
/// images by number (from 1) instead of by offset, and those images.
fn split_icon(file: &[u8]) -> Option<(Vec<u8>, Vec<&[u8]>)> {
	let (header, rest) = file.split_at_checked(6)?;
	let count = u16::from_le_bytes([header[4], header[5]]);
	if header[..4] != [0, 0, 1, 0] || count == 0 {
		return None;
	}
	let (mut group, mut images) = (header.to_vec(), Vec::new());
	let (directory, _) = rest.get(..usize::from(count) * 16)?.as_chunks::<16>();
	for (number, listed) in (1..=count).zip(directory) {
		let word = |at: usize| u32::from_le_bytes([0, 1, 2, 3].map(|i| listed[at + i])) as usize;
		images.push(file.get(word(12)..)?.get(..word(8))?);
		group.extend(&listed[..12]);
		group.extend(number.to_le_bytes());
	}
	Some((group, images))
}

/// The four numbers Windows compares versions by; a release has three.
fn number(version: &str) -> Option<[u16; 4]> {
	let parts: Option<Vec<u16>> = version.split('.').map(|part| part.parse().ok()).collect();
	let [year, month, patch] = parts?.try_into().ok()?;
	Some([year, month, patch, 0])
}

/// `VS_VERSIONINFO`: the details Explorer and the Task Manager show.
fn details(version: &str) -> Option<Vec<u8>> {
	let [a, b, c, d] = number(version)?;
	// In 32-bit numbers, low half first: the signature, the structure's
	// version, the file's and the product's, which flags are valid and the
	// flags, NT's Windows, an application, no kind of it, no date.
	let fixed = [
		0x04BD, 0xFEEF, 0, 1, b, a, d, c, b, a, d, c, 0x3F, 0, 0, 0, 4, 4, 1, 0, 0, 0, 0, 0, 0, 0,
	];
	let strings = [
		("CompanyName", "apexsur"),
		("FileDescription", "Arara"),
		("FileVersion", version),
		("InternalName", "ara"),
		("LegalCopyright", "Licensed under AGPL-3.0-or-later"),
		("OriginalFilename", "ara.exe"),
		("ProductName", "Arara"),
		("ProductVersion", version),
	]
	.map(|(key, value)| {
		let value: Vec<u16> = value.encode_utf16().chain([0]).collect();
		block(key, true, &value, &[])
	});
	// The language and code page, in hexadecimal.
	let table = block("040904B0", true, &[], &strings);
	let used = block("Translation", false, &[LANGUAGE, UTF_16], &[]);
	let children = [
		block("StringFileInfo", true, &[], &[table]),
		block("VarFileInfo", true, &[], &[used]),
	];
	let words = block("VS_VERSION_INFO", false, &fixed, &children);
	Some(words.into_iter().flat_map(u16::to_le_bytes).collect())
}

/// One block of the version details, all of whose parts start on four bytes.
fn block(key: &str, text: bool, value: &[u16], children: &[Vec<u16>]) -> Vec<u16> {
	// A value's length counts characters in text and bytes otherwise.
	let length = value.len() * if text { 1 } else { 2 };
	let mut words = vec![0, length as u16, u16::from(text)];
	words.extend(key.encode_utf16().chain([0]));
	for part in std::iter::once(value).chain(children.iter().map(Vec::as_slice)) {
		words.resize(words.len().next_multiple_of(2), 0);
		words.extend(part);
	}
	words[0] = 2 * words.len() as u16;
	words
}

#[cfg(test)]
#[path = "windows_resources_tests.rs"]
mod tests;
