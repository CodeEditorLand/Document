//! # Document::Assembly: the Document Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Document: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Document into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Backplane::Element_Assembly! {
	Name: "Document",

	Materials: [
		("Document", Notation, "Encode", "file", "text")
	],

	Requires: [],

	Provides: ["document"],
}
