//! # Document: the library target
//!
//! ## What this is
//!
//! Hosts the module tree for the `Document` binary; the behaviour lives in
//! `Source/Binary/Document.rs`.
//!
//! ## What it refuses
//!
//! - A second entry point: the library holds no `main`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

pub mod Assembly;

pub mod Binary;
