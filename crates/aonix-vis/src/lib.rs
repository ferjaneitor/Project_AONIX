//! AONIX visualization, layer 13: it shows what the formal world holds and
//! decides nothing (`docs/subsistemas/visualizacion/interno.md`).

mod model;
mod render;

pub use model::{Edge, Node, NodeKind, VisualModel, layout, values};
pub use render::{comparison_page, page, shown_inputs, svg};
