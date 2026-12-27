//! Tests of giving a window its look, on a fake view, window and layer
//! that record what they are sent, and of asking the window server for a
//! radius through fake symbols. The debug build's message checks also hold
//! each argument and return type to the fakes' signatures, which are
//! AppKit's.
use super::{COMES_ALONG, FULL_SCREEN, apply, set_radius, summon};
use crate::blur::{MAC_RADIUS, mac_look};
use objc2::{
	AnyThread, DefinedClass, define_class, msg_send,
	rc::Retained,
	runtime::{AnyObject, NSObject},
};
use std::{
	cell::{Cell, RefCell},
	ffi::{CStr, c_void},
	ptr::{self, NonNull},
	rc::Rc,
};

/// What the fakes were sent, in order.
type Log = Rc<RefCell<Vec<String>>>;

struct State {
	log: Log,
	opaque: Cell<bool>,
	number: Cell<isize>,
	window: Cell<*mut AnyObject>,
	layer: Cell<*mut AnyObject>,
	active: Cell<bool>,
	style: Cell<usize>,
}

impl State {
	fn say(&self, what: String) {
		self.log.borrow_mut().push(what);
	}
}

/// A color's description, as `NSColor` gives it.
fn name_of(color: *mut AnyObject) -> &'static str {
	let class = |name: &CStr| {
		let color_class = objc2::runtime::AnyClass::get(c"NSColor").expect("AppKit");
		let selector = objc2::runtime::Sel::register(name);
		// SAFETY: both are class methods of NSColor taking nothing.
		let found: *mut AnyObject =
			unsafe { objc2::runtime::MessageReceiver::send_message(color_class, selector, ()) };
		found
	};
	if color == class(c"clearColor") {
		"clear"
	} else if color == class(c"windowBackgroundColor") {
		"windowBackground"
	} else {
		"other"
	}
}

define_class!(
	// SAFETY: NSObject has no subclassing requirements, and the class does
	// not implement `Drop`.
	#[unsafe(super(NSObject))]
	#[ivars = State]
	struct Fake;

	impl Fake {
		#[unsafe(method(window))]
		fn window(&self) -> *mut AnyObject {
			self.ivars().window.get()
		}

		#[unsafe(method(layer))]
		fn layer(&self) -> *mut AnyObject {
			self.ivars().layer.get()
		}

		#[unsafe(method(setAlphaValue:))]
		fn set_alpha(&self, alpha: f64) {
			self.ivars().say(format!("window alpha {alpha}"));
		}

		#[unsafe(method(setOpacity:))]
		fn set_opacity(&self, opacity: f32) {
			self.ivars().say(format!("layer opacity {opacity}"));
		}

		#[unsafe(method(isOpaque))]
		fn is_opaque(&self) -> bool {
			self.ivars().opaque.get()
		}

		#[unsafe(method(setOpaque:))]
		fn set_opaque(&self, opaque: bool) {
			self.ivars().opaque.set(opaque);
			self.ivars().say(format!("opaque {opaque}"));
		}

		#[unsafe(method(setBackgroundColor:))]
		fn set_background(&self, color: *mut AnyObject) {
			self.ivars().say(format!("background {}", name_of(color)));
		}

		#[unsafe(method(windowNumber))]
		fn window_number(&self) -> isize {
			self.ivars().number.get()
		}

		#[unsafe(method(isActive))]
		fn is_active(&self) -> bool {
			self.ivars().active.get()
		}

		#[unsafe(method(styleMask))]
		fn style_mask(&self) -> usize {
			self.ivars().style.get()
		}

		#[unsafe(method(collectionBehavior))]
		fn behavior(&self) -> usize {
			0x80
		}

		#[unsafe(method(setCollectionBehavior:))]
		fn set_behavior(&self, behavior: usize) {
			self.ivars().say(format!("behavior {behavior:#x}"));
		}

		#[unsafe(method(hide:))]
		fn hide(&self, _sender: *mut AnyObject) {
			self.ivars().active.set(false);
			self.ivars().say("hide".into());
		}

		#[unsafe(method(unhide:))]
		fn unhide(&self, _sender: *mut AnyObject) {
			self.ivars().say("unhide".into());
		}

		#[unsafe(method(deminiaturize:))]
		fn deminiaturize(&self, _sender: *mut AnyObject) {
			self.ivars().say("out of the Dock".into());
		}

		#[unsafe(method(activateIgnoringOtherApps:))]
		fn activate(&self, others: bool) {
			self.ivars().active.set(true);
			self.ivars().say(format!("activate {others}"));
		}

		#[unsafe(method(makeKeyAndOrderFront:))]
		fn order_front(&self, _sender: *mut AnyObject) {
			self.ivars().say("front".into());
		}
	}
);

fn fake(log: &Log) -> Retained<Fake> {
	let state = State {
		log: log.clone(),
		opaque: Cell::new(true),
		number: Cell::new(42),
		window: Cell::new(ptr::null_mut()),
		layer: Cell::new(ptr::null_mut()),
		active: Cell::new(false),
		style: Cell::new(0),
	};
	let object = Fake::alloc().set_ivars(state);
	// SAFETY: NSObject's `init` takes nothing and returns the object.
	unsafe { msg_send![super(object), init] }
}

fn raw(object: &Fake) -> *mut AnyObject {
	ptr::from_ref(object).cast_mut().cast()
}

/// A view with a window and a layer, and what they are sent.
struct Scene {
	view: Retained<Fake>,
	window: Retained<Fake>,
	layer: Retained<Fake>,
	log: Log,
}

fn scene() -> Scene {
	let log = Log::default();
	let (view, window, layer) = (fake(&log), fake(&log), fake(&log));
	view.ivars().window.set(raw(&window));
	view.ivars().layer.set(raw(&layer));
	Scene {
		view,
		window,
		layer,
		log,
	}
}

impl Scene {
	/// What applying the look of `opacity` and `blur` sends, then the
	/// server calls as `radius N of window`.
	fn apply(&self, opacity: usize, blur: bool) -> Vec<String> {
		let log = self.log.clone();
		let server = |number, radius| {
			log
				.borrow_mut()
				.push(format!("radius {radius} of {number}"));
		};
		// SAFETY: the fake view lives through the call.
		unsafe { apply(raw(&self.view), mac_look(opacity, blur), server) };
		std::mem::take(&mut *self.log.borrow_mut())
	}
}

#[test]
fn a_window_never_blurred_is_only_faded_and_keeps_its_backing() {
	let scene = scene();
	assert_eq!(
		scene.apply(70, false),
		["window alpha 0.7", "layer opacity 1"]
	);
	assert_eq!(
		scene.apply(100, true),
		["window alpha 1", "layer opacity 1"]
	);
	assert!(scene.window.ivars().opaque.get());
	assert!(scene.layer.ivars().log.borrow().is_empty());
}

#[test]
fn a_blurred_window_fades_its_layer_over_a_clear_backing() {
	let scene = scene();
	assert_eq!(
		scene.apply(70, true),
		[
			"window alpha 1".to_owned(),
			"layer opacity 0.7".to_owned(),
			"opaque false".to_owned(),
			"background clear".to_owned(),
			format!("radius {MAC_RADIUS} of 42"),
		]
	);
}

#[test]
fn turning_blur_off_restores_the_backing_and_the_radius() {
	for (opacity, blur) in [(70, false), (100, true)] {
		let scene = scene();
		scene.apply(70, true);
		let alpha = opacity as f64 / 100.0;
		assert_eq!(
			scene.apply(opacity, blur),
			[
				format!("window alpha {alpha}"),
				"layer opacity 1".to_owned(),
				"opaque true".to_owned(),
				"background windowBackground".to_owned(),
				"radius 0 of 42".to_owned(),
			]
		);
		// And once restored, it is as one never blurred.
		assert_eq!(scene.apply(opacity, blur).len(), 2);
	}
}

#[test]
fn a_changed_opacity_while_blurred_asks_for_the_radius_again() {
	let scene = scene();
	scene.apply(70, true);
	let sent = scene.apply(85, true);
	assert_eq!(sent[1], "layer opacity 0.85");
	assert_eq!(sent.last().unwrap(), &format!("radius {MAC_RADIUS} of 42"));
}

#[test]
fn a_view_without_a_window_is_left_alone() {
	let scene = scene();
	scene.view.ivars().window.set(ptr::null_mut());
	assert_eq!(scene.apply(70, true), Vec::<String>::new());
}

#[test]
fn a_view_without_a_layer_still_gets_the_window_blurred() {
	let scene = scene();
	scene.view.ivars().layer.set(ptr::null_mut());
	let sent = scene.apply(70, true);
	assert_eq!(sent[..2], ["window alpha 1", "opaque false"]);
	assert_eq!(sent.len(), 4);
}

#[test]
fn a_window_the_server_does_not_know_is_not_asked_about() {
	for number in [-1, 0, isize::MAX] {
		let scene = scene();
		scene.window.ivars().number.set(number);
		let sent = scene.apply(70, true);
		assert_eq!(sent.last().unwrap(), "background clear", "{number}");
	}
}

thread_local! {
	static ASKED: Cell<Option<(i32, u32, i32)>> = const { Cell::new(None) };
}

extern "C" fn connection() -> i32 {
	7
}

extern "C" fn radius_of(connection: i32, window: u32, radius: i32) -> i32 {
	ASKED.set(Some((connection, window, radius)));
	1000
}

fn symbols(lacking: &'static CStr) -> impl Fn(&CStr) -> Option<NonNull<c_void>> {
	move |name| {
		let address: *const () = match name.to_bytes() {
			_ if name == lacking => return None,
			b"CGSMainConnectionID" => connection as extern "C" fn() -> i32 as _,
			b"CGSSetWindowBackgroundBlurRadius" => radius_of as extern "C" fn(i32, u32, i32) -> i32 as _,
			_ => return None,
		};
		NonNull::new(address.cast_mut().cast())
	}
}

#[test]
fn the_radius_goes_to_the_server_on_this_processs_connection() {
	assert_eq!(set_radius(symbols(c""), 42, 20), Some(1000));
	assert_eq!(ASKED.take(), Some((7, 42, 20)));
}

#[test]
fn a_system_without_either_symbol_is_asked_nothing() {
	for lacking in [c"CGSMainConnectionID", c"CGSSetWindowBackgroundBlurRadius"] {
		assert_eq!(set_radius(symbols(lacking), 42, 20), None);
		assert_eq!(ASKED.take(), None, "{lacking:?}");
	}
}

#[test]
fn this_system_has_both_symbols() {
	for name in [c"CGSMainConnectionID", c"CGSSetWindowBackgroundBlurRadius"] {
		assert!(crate::sys::dl::any_symbol(name).is_some(), "{name:?}");
	}
}

/// What one press of the summoning chord sends to `app` and the window.
fn pressed(scene: &Scene, app: &Fake) -> Vec<String> {
	// SAFETY: the fakes answer the messages and live through the call.
	unsafe { summon(raw(app), raw(&scene.view)) };
	std::mem::take(&mut *scene.log.borrow_mut())
}

#[test]
fn a_press_brings_the_window_to_the_space_in_view_and_the_next_hides_it() {
	let scene = scene();
	let app = fake(&scene.log);
	let comes = format!("behavior {:#x}", 0x80 | COMES_ALONG);
	let shown = [
		&*comes,
		"unhide",
		"out of the Dock",
		"activate true",
		"front",
	];
	for round in 0..2 {
		assert_eq!(pressed(&scene, &app), shown, "round {round}");
		assert_eq!(pressed(&scene, &app), ["hide"], "round {round}");
	}
}

#[test]
fn a_full_screen_window_keeps_the_space_it_is() {
	let scene = scene();
	scene.window.ivars().style.set(FULL_SCREEN | 0xf);
	let app = fake(&scene.log);
	assert_eq!(
		pressed(&scene, &app),
		["unhide", "out of the Dock", "activate true", "front"]
	);
}

#[test]
fn a_view_that_lost_its_window_brings_nothing_forward() {
	let scene = scene();
	scene.view.ivars().window.set(ptr::null_mut());
	let app = fake(&scene.log);
	assert_eq!(pressed(&scene, &app), [""; 0]);
	app.ivars().active.set(true);
	assert_eq!(pressed(&scene, &app), ["hide"], "the app can still leave");
}
