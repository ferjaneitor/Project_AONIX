//! AONIX visualization, layer 13: it shows what the formal world holds and
//! decides nothing (`docs/subsistemas/visualizacion/interno.md`).

mod font;
mod interaction;
mod model;
mod render;
mod scene;

pub use interaction::Viewer;
pub use model::{Edge, Node, NodeKind, VisualModel, layout, values};
pub use render::{comparison_page, page, shown_inputs, svg};
pub use scene::{BACKGROUND, Look, Mark, Mesh, ONE, Vertex, ZERO, panel, tessellate};
