#![feature(cfg_sanitize)]
#![feature(portable_simd)]
#![feature(stmt_expr_attributes)]
//! Arara: a small software-rendered terminal emulator.
//!
//! Module map (see `docs/architecture.md` for the full picture):
//! - `term`, `parser`: terminal emulation core (grid state and escape sequences).
//! - `pty`: shell processes and the background output reader.
//! - `app`: winit event loop, input handling and frame composition.
//! - `render`, `ui`, `input`: pure helpers for pixels, layout and key encoding.

// Miri runs no C, and the sanitizers follow only memory that the system's
// allocator hands out (docs/testing.md).
#[cfg_attr(
	not(any(miri, sanitize = "address", sanitize = "thread")),
	global_allocator
)]
#[cfg_attr(
	any(miri, sanitize = "address", sanitize = "thread"),
	expect(dead_code)
)]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(target_os = "macos")]
mod about_menu;
mod allocator;
mod app;
mod bench;
mod blur;
#[cfg(all(test, unix))]
mod busy_tests;
#[cfg(target_os = "linux")]
mod cgroup;
#[cfg(target_os = "linux")]
mod cgroup_tree;
mod cli;
mod clipboard;
#[cfg(all(unix, any(test, not(any(target_os = "macos", target_os = "ios")))))]
mod clipboard_files;
#[cfg(test)]
#[path = "../build/codename.rs"]
mod codename;
mod config;
mod cpu;
mod cpu_baseline;
#[cfg(all(unix, not(target_os = "macos")))]
mod dbus;
#[cfg(all(test, unix))]
mod files_and_folders_tests;
mod fonts;
mod gif;
#[cfg_attr(
	not(test),
	expect(dead_code, reason = "the GPU renderers read it next (#30)")
)]
mod gpu;
mod graphics;
mod inflate;
#[cfg(unix)]
mod inproc;
mod input;
#[cfg(target_os = "ios")]
mod ios_jit;
#[cfg(target_os = "ios")]
mod ios_keyboard;
#[cfg(target_os = "ios")]
mod ios_paths;
#[cfg(target_os = "ios")]
mod ios_photos;
#[cfg(target_os = "ios")]
mod ios_scene;
#[cfg(target_os = "ios")]
mod ios_window;
// Our own loader: copying code into executable memory and calling it.
#[cfg(target_vendor = "apple")]
#[allow(unsafe_code)]
mod jit;
#[cfg(target_os = "macos")]
mod mac_hotkey;
#[cfg(target_os = "macos")]
mod mac_install;
#[cfg(all(test, target_os = "macos"))]
mod mac_keys_tests;
#[cfg(target_os = "macos")]
mod mac_layout;
#[cfg(target_os = "macos")]
mod mac_pasteboard;
#[cfg(target_os = "macos")]
mod mac_window;
mod mapped;
mod notifier;
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[cfg_attr(
	all(not(test), target_os = "macos"),
	expect(
		dead_code,
		reason = "the Metal renderer draws windows with it next (#26)"
	)
)]
mod objc;
mod parser;
#[cfg(unix)]
mod pkg;
mod platform;
mod png;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod portal;
#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
mod portal_tests;
#[cfg_attr(
	not(test),
	expect(dead_code, reason = "the Wayland present path uses it next")
)]
mod present;
mod pty;
mod render;
mod scene_pairing;
#[cfg(test)]
mod scene_pairing_tests;
#[cfg(test)]
mod scratch_tests;
mod session_store;
mod shell_integration;
mod sixel;
// Safe wrappers over the kernel calls std lacks.
#[allow(unsafe_code)]
mod sys;
mod term;
mod terminfo;
mod terminfo_caps;
mod theme;
mod theme_arara;
mod theme_community;
#[cfg(test)]
mod theme_community_tests;
mod theme_credits;
mod theme_custom;
mod theme_follow;
#[cfg(test)]
mod theme_follow_tests;
mod theme_more;
#[cfg(test)]
mod theme_palette_tests;
#[cfg(test)]
mod theme_upstream_tests;
mod ui;
mod user_dirs;
#[cfg(all(test, unix))]
mod user_dirs_tests;
mod variables;
#[cfg(test)]
mod variables_tests;
mod vt;
mod wallpaper;
mod warnings;
#[cfg(test)]
mod warnings_property_tests;
#[cfg(test)]
mod warnings_tests;
mod width;
#[cfg(test)]
#[path = "../build/windows_resources.rs"]
mod windows_resources;

#[cfg(any(test, feature = "fuzzing"))]
#[doc(hidden)]
pub mod fuzzing;
#[cfg(test)]
mod fuzzing_tests;

use cli::{Command, Paint};
use std::{
	env,
	error::Error,
	io::{stderr, stdout},
	process::ExitCode,
};

/// Runs the command line and returns the process's exit code. The binary
/// (`src/main.rs`) only forwards to it, so the emulation core can also be
/// built as a library for the fuzz targets in `fuzz/`.
pub fn cli_main() -> ExitCode {
	// First, before code built for x86-64-v2 can run on an older CPU.
	cpu_baseline::check();
	allocator::purge_eagerly();
	let command = cli::parse(env::args().skip(1));
	if cli::prints(&command) {
		show_output();
	}
	match command.map_err(Into::into).and_then(run) {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			show_output();
			eprint!("{}", cli::error(&error.to_string(), Paint::of(&stderr())));
			ExitCode::FAILURE
		}
	}
}

/// Makes what is printed next visible at the prompt this was started from.
/// Only Windows needs to be told: its releases are windowed programs.
fn show_output() {
	#[cfg(windows)]
	sys::console::attach_to_parent();
}

/// `ara --install-app`: puts the app into `~/Applications`.
#[cfg(target_os = "macos")]
fn install_app() -> Result<(), Box<dyn Error>> {
	let home = env::home_dir().ok_or("there is no home directory")?;
	let app = mac_install::install(&env::current_exe()?, &home.join("Applications"))?;
	println!(
		"Installed {}. It follows Homebrew's upgrades.",
		app.display()
	);
	Ok(())
}

#[cfg(not(target_os = "macos"))]
fn install_app() -> Result<(), Box<dyn Error>> {
	Err("--install-app is for macOS; packages for other systems add a launcher".into())
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
	let paint = Paint::of(&stdout());
	match command {
		Command::Run { app_id } => {
			#[cfg(target_os = "macos")]
			mac_install::refresh(&env::current_exe()?);
			if let Some(id) = app_id {
				platform::set_app_id(id);
			}
			config::rename_old_dirs();
			app::run()?;
		}
		Command::InstallApp => install_app()?,
		Command::Help => print!("{}", cli::help(paint)),
		Command::Version => println!("{}", cli::version(paint)),
		Command::PrintTerminfo(cli::Terminfo::Full) => print!("{}", terminfo::SOURCE),
		Command::PrintTerminfo(cli::Terminfo::Small) => print!("{}", terminfo::SMALL),
		Command::ShellIntegration(shell) => print!("{}", shell_integration::script(&shell)?),
		Command::Benchmark(args) => bench::run(args.into_iter())?,
		Command::BenchCorpus(args) => bench::print_corpus(args.into_iter())?,
	}
	Ok(())
}
