// use geo::{BoundingRect, coord};
use mapress_core::{
    primitives::{Line, Point, Polygon, Rect},
    raster::palette::Palette,
    styles::{
        fill::Fill,
        label::LabelStyle,
        line::{LineCap, LineJoin},
        stroke::Stroke,
    },
    vector::{
        mark::{LabelPosition, MarkId},
        symbol::{BlockElement, LineElement, PointElement},
    },
};

use crate::ir::{
    BlockNode, BlockStyle, LabelNode, LabelRenderPosition, LineNode, LineStyle, PointNode,
    PointStyle, RasterNode, RenderNode,
};

pub fn create_render_node_block(shape: Polygon, style: &BlockElement) -> Vec<RenderNode> {
    let mut nodes = vec![];

    for stroke in &style.stroke {
        nodes.append(&mut create_render_node_line(shape.exterior().clone(), stroke).0);
    }

    if let Some(fill) = &style.fill {
        nodes.push(RenderNode::Block(BlockNode {
            shape,
            style: BlockStyle {
                extend_rule: style.extend_rule,
                fill: fill.clone(),
            },
        }));
    }

    nodes
}

pub fn create_render_node_label(
    text: String,
    position: LabelRenderPosition,
    style: LabelStyle,
) -> RenderNode {
    RenderNode::Label(LabelNode {
        text,
        position,
        style,
    })
}

pub fn create_render_node_line(
    path: Line,
    style: &LineElement,
) -> (Vec<RenderNode>, Vec<RenderNode>) {
    let mut stroke_nodes = vec![];
    let mut fill_nodes = vec![];

    // TODO: transparent fill

    if let Some(stroke) = &style.stroke {
        let fill = match stroke {
            Stroke::Color(color) => Fill::Color(*color),
        };

        stroke_nodes.push(RenderNode::Line(LineNode {
            path: path.clone(),
            style: LineStyle {
                dash_array: vec![],
                dash_offset: 0.0,
                fill,
                line_cap: LineCap::default(),
                line_join: LineJoin::default(),
                width: style.stroke_width * 2.0 + style.width,
            },
        }));
    }

    if let Some(fill) = &style.fill {
        fill_nodes.push(RenderNode::Line(LineNode {
            path,
            style: LineStyle {
                dash_array: style.dash_array.clone(),
                dash_offset: style.dash_offset,
                fill: fill.clone(),
                line_cap: style.line_cap,
                line_join: style.line_join,
                width: style.width,
            },
        }));
    }

    (stroke_nodes, fill_nodes)
}

pub fn create_render_node_point(position: Point, style: &PointElement) -> RenderNode {
    RenderNode::Point(PointNode {
        position,
        style: PointStyle {
            pattern: style.pattern.clone(),
        },
    })
}

pub fn create_render_node_raster_from_image(rect: Rect, data: &[u8]) -> RenderNode {
    RenderNode::Raster(RasterNode {
        rect,
        data: data.to_owned(),
    })
}

pub fn create_render_node_raster_from_topo(
    rect: Rect,
    raw: &[f64],
    palette: &Palette,
) -> RenderNode {
    let mut data = vec![0; raw.len() * 4];
    let mut index = 0;
    for value in raw {
        if let Some(color) = palette.get_color(*value) {
            data[index] = color.r;
            data[index + 1] = color.g;
            data[index + 2] = color.b;
            data[index + 3] = color.a;
        } else {
            data[index] = 0;
            data[index + 1] = 0;
            data[index + 2] = 0;
            data[index + 3] = 0;
        }
        index += 4
    }

    RenderNode::Raster(RasterNode { rect, data })
}

pub fn get_label_render_position(
    position: &LabelPosition,
    mark_id: Option<MarkId>,
) -> LabelRenderPosition {
    match position {
        LabelPosition::Align(label_align) => {
            let Some(mark_id) = mark_id else {
                return LabelRenderPosition::Static(Point::default());
            };

            LabelRenderPosition::Align(*label_align, mark_id)
        }
        LabelPosition::Follow(line) => LabelRenderPosition::Follow(line.clone()),
        LabelPosition::Static(point) => LabelRenderPosition::Static(*point),
    }
}

// pub fn get_bounding_box(node: &RenderNode, font_manager: &mut FontManager) -> Option<Rect> {
//     match node {
//         RenderNode::Point(point_node) => todo!(),
//         RenderNode::Line(line_node) => line_node.path.bounding_rect(),
//         RenderNode::Block(block_node) => block_node.shape.bounding_rect(),
//         RenderNode::Label(label_node) => {
//             let Some(font) = font_manager.get_font_or_insert(&label_node.style.font) else {
//                 // TODO: default fonts?

//                 return match &label_node.position {
//                     LabelRenderPosition::Static(point) => {
//                         let x = point.x();
//                         let y = point.y();
//                         Some(Rect::new(
//                             coord! {
//                                 x: x, y: y
//                             },
//                             coord! {
//                                 x: x + label_node.text.len() as f64 * label_node.style.font.size,
//                                 y: y + label_node.style.font.size
//                             },
//                         ))
//                     }
//                     LabelRenderPosition::Follow(line_string) => todo!(),
//                 };
//             };

//             None
//         }
//         RenderNode::Raster(_) => todo!(),
//     }
// }
