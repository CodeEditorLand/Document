//! # Document::Binary::Document: the clap entry point
//!
//! ## What this is
//!
//! Parses the command line for the `Document` binary. The command carries no
//! subcommands yet, so nothing is dispatched.
//!
//! ## What it refuses
//!
//! - A dangling import: the previous `Library::Fn::Cache` module never existed
//!   and nothing read it.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use clap::Command;

fn main() {
	let Match = Command::new("Document 📄")
		.version(env!("CARGO_PKG_VERSION"))
		.author("Nikola Hristov")
		.about("Build.")
		.get_matches();

	let _ = Match;
}
