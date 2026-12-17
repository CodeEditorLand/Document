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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Document implements.
pub fn Materials() -> Vec<Material> {
	vec![Material::New(
		"Document",
		Division::Notation,
		"Encode",
		"file",
		"text",
	)]
}

/// The Division/Operation address of each material Document implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Document's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Document",
		&Materials(),
		&[],
		&["document"],
	)
}

/// Fold Document's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
