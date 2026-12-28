//! The device features the renderer turns on, asked about and enabled as
//! one chain of the Vulkan 1.2 and 1.3 feature structures, and those of the
//! optional extensions after them.
use super::types::*;
use std::{ffi::c_void, ptr};

/// Where a feature's `VkBool32` is: its index in the 1.2 or 1.3 structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flag {
	V12(usize),
	V13(usize),
}

/// The features the renderer needs, named as the specification names them.
pub(crate) const NEEDED: [(Flag, &str); 3] = [
	(Flag::V13(12), "dynamicRendering"),
	(Flag::V13(9), "synchronization2"),
	(Flag::V12(37), "timelineSemaphore"),
];

/// A feature structure of the optional extensions', whose first
/// `VkBool32` is the feature the renderer uses, as in
/// `VkPhysicalDevicePresentModeFifoLatestReadyFeaturesKHR`. Some have a
/// second (`VkPhysicalDeviceFaultFeaturesEXT`'s vendor binary), which
/// `unused` gives room for, kept off.
#[repr(C)]
pub(crate) struct OneFeature {
	pub s_type: i32,
	pub next: *mut c_void,
	pub enabled: u32,
	pub unused: u32,
}

/// `VkPhysicalDeviceFeatures2`, the 1.2 and 1.3 features and the optional
/// extensions'. [`Self::chain`] links them for a call: links made any earlier
/// would dangle once this moves, and even in a `Box`, whose moves promise the
/// compiler that nothing else points into it.
pub(crate) struct Features {
	pub head: PhysicalDeviceFeatures2,
	pub v12: Vulkan12Features,
	pub v13: Vulkan13Features,
	pub extra: Vec<OneFeature>,
}

impl Features {
	/// Every feature off, for the driver to fill in.
	pub(crate) fn none() -> Self {
		Self::none_with(&[])
	}

	/// Every feature off, with the one-flag structures of types `extra`.
	pub(crate) fn none_with(extra: &[i32]) -> Self {
		let extra = extra.iter().map(|&s_type| OneFeature {
			s_type,
			next: ptr::null_mut(),
			enabled: 0,
			unused: 0,
		});
		Self {
			head: PhysicalDeviceFeatures2 {
				s_type: STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,
				next: ptr::null_mut(),
				features: [0; 55],
			},
			v12: Vulkan12Features {
				s_type: STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES,
				next: ptr::null_mut(),
				flags: [0; 47],
			},
			v13: Vulkan13Features {
				s_type: STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES,
				next: ptr::null_mut(),
				flags: [0; 15],
			},
			extra: extra.collect(),
		}
	}

	/// Links the structures where they are now and returns the first, for a
	/// Vulkan call to read or fill in. The links hold until this is used
	/// again or moved.
	pub(crate) fn chain(&mut self) -> *mut PhysicalDeviceFeatures2 {
		let mut next: *mut c_void = ptr::null_mut();
		for link in self.extra.iter_mut().rev() {
			link.next = next;
			next = (&raw mut *link).cast();
		}
		self.v13.next = next;
		self.v12.next = (&raw mut self.v13).cast();
		self.head.next = (&raw mut self.v12).cast();
		&raw mut self.head
	}

	/// Only the features the renderer needs on, and those of types
	/// `extra`.
	pub(crate) fn needed(extra: &[i32]) -> Self {
		let mut features = Self::none_with(extra);
		for (flag, _) in NEEDED {
			*features.flag(flag) = 1;
		}
		for link in &mut features.extra {
			link.enabled = 1;
		}
		features
	}

	fn flag(&mut self, flag: Flag) -> &mut u32 {
		match flag {
			Flag::V12(index) => &mut self.v12.flags[index],
			Flag::V13(index) => &mut self.v13.flags[index],
		}
	}

	pub(crate) fn get(&self, flag: Flag) -> bool {
		match flag {
			Flag::V12(index) => self.v12.flags[index] != 0,
			Flag::V13(index) => self.v13.flags[index] != 0,
		}
	}

	/// The first feature the renderer needs that is off.
	pub(crate) fn missing(&self) -> Option<&'static str> {
		let mut needed = NEEDED.iter();
		needed
			.find(|&&(flag, _)| !self.get(flag))
			.map(|&(_, name)| name)
	}
}
