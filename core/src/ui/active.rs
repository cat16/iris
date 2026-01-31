use crate::{LayerId, MaskIdx, PrimitiveHandle, TextureHandle, UiRegion, WidgetId};

/// important non rendering data for retained drawing
#[derive(Debug)]
pub struct ActiveData {
    pub id: WidgetId,
    pub region: UiRegion,
    pub parent: Option<WidgetId>,
    pub textures: Vec<TextureHandle>,
    pub primitives: Vec<PrimitiveHandle>,
    pub children: Vec<WidgetId>,
    pub mask: MaskIdx,
    pub layer: LayerId,
}
