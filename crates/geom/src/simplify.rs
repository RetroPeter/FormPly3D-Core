//! Display levels of detail for triangle meshes. Simplification and error measurement live in
//! plycore-tess.

pub use plycore_tess::simplify::{Level, MAX_TRIANGLES, levels};

#[cfg(test)]
#[path = "simplify_tests.rs"]
mod tests;
