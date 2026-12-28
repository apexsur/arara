//! Tests of the feature chain: how it is linked, which features the
//! renderer turns on, and which missing one a device is refused for.
use super::{
	features::{Features, Flag, NEEDED, OneFeature},
	types::*,
};
use std::ptr;

/// Every flag of the 1.2 and 1.3 structures.
fn every_flag() -> impl Iterator<Item = Flag> {
	(0..47).map(Flag::V12).chain((0..15).map(Flag::V13))
}

#[test]
fn the_chain_links_the_1_2_then_the_1_3_features_where_they_are_now() {
	let mut features = Features::none();
	assert!(features.head.next.is_null() && features.v12.next.is_null());
	// Linked once, moved, and linked again.
	features.chain();
	let mut moved = [features];
	let features = &mut moved[0];
	assert!(ptr::eq(features.chain(), &features.head));
	assert_eq!(
		features.head.s_type,
		STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2
	);
	assert_eq!(
		(features.v12.s_type, features.v13.s_type),
		(51, 53),
		"VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES and _1_3_"
	);
	assert!(ptr::eq(features.head.next.cast(), &features.v12));
	assert!(ptr::eq(features.v12.next.cast(), &features.v13));
	assert!(features.v13.next.is_null());
}

#[test]
fn nothing_is_on_until_the_driver_says_so() {
	let features = Features::none();
	assert!(every_flag().all(|flag| !features.get(flag)));
	assert!(features.head.features.iter().all(|&flag| flag == 0));
}

#[test]
fn the_renderer_turns_on_dynamic_rendering_synchronization2_and_timeline_semaphores() {
	let names: Vec<_> = NEEDED.iter().map(|&(_, name)| name).collect();
	assert_eq!(
		names,
		["dynamicRendering", "synchronization2", "timelineSemaphore"]
	);
	// Their places in VkPhysicalDeviceVulkan13Features and
	// VkPhysicalDeviceVulkan12Features.
	let flags: Vec<_> = NEEDED.iter().map(|&(flag, _)| flag).collect();
	assert_eq!(flags, [Flag::V13(12), Flag::V13(9), Flag::V12(37)]);
	let needed = Features::needed(&[]);
	let on: Vec<_> = every_flag().filter(|&flag| needed.get(flag)).collect();
	assert_eq!(on, [Flag::V12(37), Flag::V13(9), Flag::V13(12)]);
	// As VkBool32 VK_TRUE, which is 1, not just nonzero.
	assert_eq!(
		(
			needed.v12.flags[37],
			needed.v13.flags[9],
			needed.v13.flags[12]
		),
		(1, 1, 1)
	);
	assert!(needed.head.features.iter().all(|&flag| flag == 0));
}

/// Turns on every flag of a chain through its links alone, as a driver does,
/// and returns the types it met.
fn fill(first: *mut PhysicalDeviceFeatures2) -> Vec<i32> {
	let mut types = Vec::new();
	let mut next: *mut OneFeature = first.cast();
	while !next.is_null() {
		// SAFETY: every structure starts with its type.
		let s_type = unsafe { (*next).s_type };
		// SAFETY: the next one follows the type.
		let following = unsafe { (*next).next };
		types.push(s_type);
		let flags = match s_type {
			STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2 => 55,
			51 => 47,
			53 => 15,
			_ => 1,
		};
		// SAFETY: the flags follow the two, that many in each type.
		let first = unsafe { &raw mut (*next).enabled };
		// SAFETY: as above, and nothing else uses the structure meanwhile.
		unsafe { std::slice::from_raw_parts_mut(first, flags) }.fill(1);
		next = following.cast();
	}
	types
}

#[test]
fn what_a_driver_writes_through_the_links_is_read_back() {
	// Under Miri this also checks that the links may be written through:
	// those into a `Box` that had moved since were not.
	let mut features = Features::none_with(&[7, 9]);
	assert_eq!(features.missing(), Some("dynamicRendering"));
	assert_eq!(
		fill(features.chain()),
		[STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2, 51, 53, 7, 9]
	);
	assert_eq!(features.missing(), None);
	assert!(every_flag().all(|flag| features.get(flag)));
	assert!(features.extra.iter().all(|link| link.enabled == 1));
	assert!(features.head.features.iter().all(|&flag| flag == 1));
	// The second flag of an extension's structure is not the driver's here.
	assert!(features.extra.iter().all(|link| link.unused == 0));
}

/// Features with every flag on but `off`.
fn all_but(off: &[Flag]) -> Features {
	let mut features = Features::none();
	features.v12.flags = [1; 47];
	features.v13.flags = [1; 15];
	for &flag in off {
		match flag {
			Flag::V12(index) => features.v12.flags[index] = 0,
			Flag::V13(index) => features.v13.flags[index] = 0,
		}
	}
	features
}

#[test]
fn a_device_lacks_the_first_needed_feature_it_does_not_have() {
	assert_eq!(all_but(&[]).missing(), None);
	for (flag, name) in NEEDED {
		assert_eq!(all_but(&[flag]).missing(), Some(name), "{flag:?}");
	}
	assert_eq!(
		all_but(&[Flag::V12(37), Flag::V13(9)]).missing(),
		Some("synchronization2")
	);
	assert_eq!(Features::none().missing(), Some("dynamicRendering"));
	// Only the needed ones count.
	let unneeded: Vec<_> = every_flag()
		.filter(|flag| NEEDED.iter().all(|(needed, _)| needed != flag))
		.collect();
	assert_eq!(unneeded.len(), 47 + 15 - 3);
	assert_eq!(all_but(&unneeded).missing(), None);
}

#[test]
fn any_nonzero_vk_bool32_counts_as_true() {
	// Drivers write VK_TRUE, but a nonzero value is read as true in C too.
	let mut features = all_but(&[]);
	features.v13.flags[12] = 0xff;
	features.v12.flags[37] = 2;
	assert!(features.get(Flag::V13(12)) && features.get(Flag::V12(37)));
	assert_eq!(features.missing(), None);
}

#[test]
fn one_flag_structures_follow_the_1_3_features_in_order() {
	use std::mem::{offset_of, size_of};
	// `VkPhysicalDevicePresentModeFifoLatestReadyFeaturesKHR` and its like.
	assert_eq!(size_of::<OneFeature>(), 24);
	assert_eq!(offset_of!(OneFeature, enabled), 16);
	// Room for a second flag, as `VkPhysicalDeviceFaultFeaturesEXT` has.
	assert_eq!(offset_of!(OneFeature, unused), 20);
	let mut features = Features::none_with(&[7, 9, 11]);
	features.chain();
	let types: Vec<_> = features.extra.iter().map(|link| link.s_type).collect();
	assert_eq!(types, [7, 9, 11]);
	assert!(ptr::eq(features.v13.next.cast(), &features.extra[0]));
	assert!(ptr::eq(features.extra[0].next.cast(), &features.extra[1]));
	assert!(ptr::eq(features.extra[1].next.cast(), &features.extra[2]));
	assert!(features.extra[2].next.is_null());
	// Off, for the driver to say.
	assert!(features.extra.iter().all(|link| link.enabled == 0));
}

#[test]
fn needed_turns_on_the_one_flag_structures_it_is_given_and_no_others() {
	let mut needed = Features::needed(&[1_000_361_000]);
	needed.chain();
	assert_eq!(needed.extra.len(), 1);
	assert_eq!(
		(needed.extra[0].s_type, needed.extra[0].enabled),
		(1_000_361_000, 1)
	);
	assert!(ptr::eq(needed.v13.next.cast(), &needed.extra[0]));
	assert!(needed.extra[0].next.is_null());
	// Without any, the chain ends at the 1.3 features as before.
	let mut plain = Features::needed(&[]);
	plain.chain();
	assert!(plain.extra.is_empty() && plain.v13.next.is_null());
	assert!(Features::none().extra.is_empty());
}
