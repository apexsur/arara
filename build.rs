//! Pass the release codename from Cargo metadata into the application, and
//! give the Windows executable its icon and version details.
use std::{env, fs, path::PathBuf};

#[path = "build/codename.rs"]
mod codename;
#[path = "build/windows_resources.rs"]
mod windows_resources;

/// The icon Explorer, the taskbar and the installer show.
const WINDOWS_ICON: &str = "assets/icon.windows/arara.ico";

fn main() {
	let target = |key: &str| env::var(format!("CARGO_CFG_TARGET_{key}")).unwrap_or_default();
	if target("OS") == "ios" {
		println!("cargo:rustc-link-lib=framework=Foundation");
		println!("cargo:rustc-link-lib=framework=PhotosUI");
	}
	println!("cargo:rerun-if-changed=Cargo.toml");
	println!("cargo:rerun-if-changed=build");
	let manifest = fs::read_to_string("Cargo.toml").expect("read Cargo.toml");
	let codename =
		codename::package_codename(&manifest).expect("package metadata must define a codename");
	println!("cargo:rustc-env=ARARA_CODENAME={codename}");
	// Microsoft's linker and LLVM's take a resource file as it is; GNU's
	// does not. The tests are linked with it too, to ask Windows about it.
	if target("OS") == "windows" && target("ENV") == "msvc" {
		println!("cargo:rerun-if-changed={WINDOWS_ICON}");
		let icon = fs::read(WINDOWS_ICON).expect("read the Windows icon");
		let version = env::var("CARGO_PKG_VERSION").expect("Cargo sets the version");
		let resources = windows_resources::resource_file(&icon, &version)
			.expect("the icon is an icon file and the version is numbers");
		let path = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("arara.res");
		fs::write(&path, resources).expect("write the Windows resources");
		println!("cargo:rustc-link-arg={}", path.display());
	}
}
