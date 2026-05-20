use mapress_core::{
    primitives::{Line, Point, Polygon, Rect},
    raster::palette::Palette,
    styles::{
        fill::Fill,
        label::LabelStyle,
        line::{LineCap, LineJoin},
        stroke::Stroke,
    },
    vector::symbol::{BlockElement, LineElement, PointElement},
};

use crate::ir::{
    BlockNode, BlockStyle, LabelNode, LabelRenderPosition, LineNode, LineStyle, PointNode,
    PointStyle, RasterNode, RenderNode,
};

pub fn create_render_node_block(shape: &Polygon, style: &BlockElement) -> Vec<RenderNode> {
    let mut nodes = vec![];

    if let Some(fill) = &style.fill {
        nodes.push(RenderNode::Block(BlockNode {
            shape: shape.clone(),
            style: BlockStyle {
                extend_rule: style.extend_rule,
                fill: fill.clone(),
            },
        }));
    }

    for stroke in &style.stroke {
        nodes.append(&mut create_render_node_line(shape.exterior(), stroke).0);
    }

    nodes
}

pub fn create_render_node_label(
    text: &str,
    position: &LabelRenderPosition,
    style: &LabelStyle,
) -> RenderNode {
    RenderNode::Label(LabelNode {
        text: text.to_owned(),
        position: position.clone(),
        font: style.font.clone(),
        style: style.clone(),
    })
}

pub fn create_render_node_line(
    path: &Line,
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
            path: path.clone(),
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

pub fn create_render_node_point(position: &Point, style: &PointElement) -> RenderNode {
    RenderNode::Point(PointNode {
        position: *position,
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
    use mapress_core::styles::color::Color;

    fn lerp_u8(start: u8, end: u8, t: f64) -> u8 {
        (start as f64 + (end as f64 - start as f64) * t).round() as u8
    }

    fn lerp_color(c1: Color, c2: Color, t: f64) -> Color {
        Color::new_rgb(
            lerp_u8(c1.r, c2.r, t),
            lerp_u8(c1.g, c2.g, t),
            lerp_u8(c1.b, c2.b, t),
        )
    }

    fn get_terrain_color(height: f64) -> Color {
        // Clamp input to ensure safe array boundaries
        let h = height.clamp(-1.0, 1.0);

        // Define the checkpoints: (height_key, color)
        // We space these from -1.0 up to 1.0
        let palette: &[(f64, Color)] = &[
            (-1.0, Color::new_rgb(0, 0, 128)),    // Deep Ocean
            (-0.1, Color::new_rgb(30, 144, 255)), // Shallow Coast
            (0.0, Color::new_rgb(240, 230, 140)), // Beach / Sand
            (0.1, Color::new_rgb(34, 139, 34)),   // Plains / Light Grass
            (0.4, Color::new_rgb(0, 100, 0)),     // Forest / Dark Green
            (0.7, Color::new_rgb(139, 69, 19)),   // Mountain Dirt / Brown
            (0.9, Color::new_rgb(128, 128, 128)), // Rock / Grey
            (1.0, Color::new_rgb(255, 255, 255)), // Snow Caps / White
        ];

        // Find the two checkpoints our current height falls between
        for i in 0..palette.len() - 1 {
            let (left_h, left_color) = palette[i];
            let (right_h, right_color) = palette[i + 1];

            if h >= left_h && h <= right_h {
                // Calculate how far we are between left and right (0.0 to 1.0)
                let t = (h - left_h) / (right_h - left_h);
                return lerp_color(left_color, right_color, t);
            }
        }

        // Fallback (handled by clamp, but satisfies compiler)
        palette[palette.len() - 1].1
    }

    let mut data = vec![0; raw.len() * 4];
    for (i, value) in raw.iter().enumerate() {
        if let Some(color) = palette.get_color(*value) {
            let color = get_terrain_color(*value);
            data[i * 4] = color.r;
            data[i * 4 + 1] = color.g;
            data[i * 4 + 2] = color.b;
            data[i * 4 + 3] = color.a;
        }
    }

    RenderNode::Raster(RasterNode { rect, data })
}
