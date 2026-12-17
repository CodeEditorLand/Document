//! # Document::Build: bake the crate version
//!
//! ## What this is
//!
//! Reads `Cargo.toml`, emits `CARGO_PKG_VERSION` from the manifest's own
//! version, and declares the rerun trigger for the manifest.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason, because a binary carrying no version is worse than a failed
//!   build.
//!
//! Implementation detail: `Manifest` and `Package` are the deserialisation
//! shapes `main` alone reads, so they live here rather than at their own
//! addresses.

use Backplane::Build::Build;
use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Directives.Watch("Cargo.toml");

	let Text = std::fs::read_to_string("Cargo.toml")?;

	let Manifest = toml::from_str::<Manifest>(&Text)?;

	Directives.Set("CARGO_PKG_VERSION", &Manifest.package.version);

	Directives.Validate()?;

	for Line in Directives.Lines() {
		println!("{Line}");
	}

	Ok(())
}
