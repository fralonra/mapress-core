use contour::ContourBuilder;
use geo::Simplify;
use mapress_core::{
    primitives::{Line, Point, Polygon, Rect},
    raster::palette::Palette,
    styles::{
        color::Color,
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

pub fn create_render_node_block(
    shape: Polygon,
    style: &BlockElement,
    opacity: f64,
) -> Vec<RenderNode> {
    let mut nodes = vec![];

    if let Some(fill) = &style.fill {
        nodes.push(RenderNode::Block((
            opacity,
            BlockNode {
                shape: shape.clone(),
                style: BlockStyle {
                    extend_rule: style.extend_rule,
                    fill: fill.clone(),
                },
            },
        )));
    }

    for stroke in &style.stroke {
        #[cfg(feature = "heap_alloc")]
        let stroke = &stroke.read();

        let (stroke_nodes, fill_nodes) =
            &mut create_render_node_line(shape.exterior().clone(), stroke, opacity);
        nodes.append(fill_nodes);
        nodes.append(stroke_nodes);

        for interior in shape.interiors() {
            let (stroke_nodes, fill_nodes) =
                &mut create_render_node_line(interior.clone(), stroke, opacity);
            nodes.append(fill_nodes);
            nodes.append(stroke_nodes);
        }
    }

    nodes
}

pub fn create_render_node_label(
    text: String,
    position: LabelRenderPosition,
    style: LabelStyle,
    opacity: f64,
) -> RenderNode {
    RenderNode::Label((
        opacity,
        LabelNode {
            text,
            position,
            style,
        },
    ))
}

pub fn create_render_node_line(
    path: Line,
    style: &LineElement,
    opacity: f64,
) -> (Vec<RenderNode>, Vec<RenderNode>) {
    let mut stroke_nodes = vec![];
    let mut fill_nodes = vec![];

    // TODO: transparent fill

    if let Some(stroke) = &style.stroke {
        let fill = match stroke {
            Stroke::Color(color) => Fill::Color(*color),
        };

        stroke_nodes.push(RenderNode::Line((
            opacity,
            LineNode {
                path: path.clone(),
                style: LineStyle {
                    dash_array: vec![],
                    dash_offset: 0.0,
                    fill,
                    line_cap: LineCap::default(),
                    line_join: LineJoin::default(),
                    width: style.stroke_width * 2.0 + style.width,
                },
            },
        )));
    }

    if let Some(fill) = &style.fill {
        fill_nodes.push(RenderNode::Line((
            opacity,
            LineNode {
                path,
                style: LineStyle {
                    dash_array: style.dash_array.clone(),
                    dash_offset: style.dash_offset,
                    fill: fill.clone(),
                    line_cap: style.line_cap,
                    line_join: style.line_join,
                    width: style.width,
                },
            },
        )));
    }

    (stroke_nodes, fill_nodes)
}

pub fn create_render_node_point(position: Point, style: &PointElement, opacity: f64) -> RenderNode {
    RenderNode::Point((
        opacity,
        PointNode {
            position,
            style: PointStyle {
                pattern: style.pattern.clone(),
            },
        },
    ))
}

pub fn create_render_node_external_from_image(
    bounds: Rect,
    data: Box<Vec<u8>>,
    opacity: f64,
) -> RenderNode {
    RenderNode::Raster((opacity, RasterNode { bounds, data }))
}

pub fn create_render_node_raster_from_topo(
    bounds: Rect,
    raw: &[f64],
    palette: &Palette,
    opacity: f64,
) -> Vec<RenderNode> {
    let mut nodes = vec![];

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
    nodes.push(RenderNode::Raster((
        opacity,
        RasterNode {
            bounds,
            data: Box::new(data),
        },
    )));

    let (thresholds, colors): (Vec<f64>, Vec<Color>) = palette.get_contours().unzip();

    let builder = ContourBuilder::new(bounds.width() as usize, bounds.height() as usize, false);
    match builder.lines(raw, &thresholds) {
        Ok(lines) => {
            let mut chunked_paths = vec![];

            for (index, line) in lines.iter().enumerate() {
                for path in &line.geometry().0 {
                    // TODO: other natural fix?
                    let path = path.simplify(1.0);

                    let mut is_last_point_at_edge = false;
                    let mut chunked_path = Line::empty();
                    for coord in &path.0 {
                        let is_point_at_edge = coord.x as usize == 0
                            || coord.y as usize == 0
                            || coord.x as usize == bounds.width() as usize
                            || coord.y as usize == bounds.height() as usize;

                        if is_last_point_at_edge && is_point_at_edge {
                            if chunked_path.0.len() > 1 {
                                chunked_paths.push((chunked_path, index));
                            }
                            chunked_path = Line::empty();
                        }
                        chunked_path.0.push(*coord);

                        is_last_point_at_edge = is_point_at_edge;
                    }

                    if chunked_path.0.len() > 1 {
                        chunked_paths.push((chunked_path, index));
                    }
                }
            }

            for (path, index) in chunked_paths {
                let color = colors[index];

                nodes.push(RenderNode::Line((
                    opacity,
                    LineNode {
                        path,
                        style: LineStyle {
                            dash_array: vec![],
                            dash_offset: 0.0,
                            fill: Fill::Color(color),
                            line_cap: LineCap::default(),
                            line_join: LineJoin::default(),
                            width: 1.0,
                        },
                    },
                )));
            }
        }
        Err(err) => {
            log::error!("Failed to calculate contour lines: {}", err);
        }
    }

    nodes
}

pub fn merge_rects(mut this: Rect, other: Rect) {
    this.set_min(Point::new(
        this.min().x.min(other.min().x),
        this.min().y.min(other.min().y),
    ));
    this.set_max(Point::new(
        this.max().x.max(other.max().x),
        this.max().y.max(other.max().y),
    ));
}
