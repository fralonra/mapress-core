use std::cell::{Cell, RefCell};

use mapress_cartographer::{
    backend::BackendTrait,
    ir::{
        BlockNode, BlockStyle, LabelNode, LabelRenderPosition, LineNode, LineStyle, PointNode,
        PointStyle, RasterNode, RenderNode,
    },
};
use mapress_core::{
    primitives,
    styles::{fill, font, line, pattern},
};
use skia_safe::{
    AlphaType, Canvas, Color, ColorType, ContourMeasureIter, Data, FontMgr, FontStyle, ImageInfo,
    Paint, PaintCap, PaintJoin, PaintStyle, Path, PathBuilder, PathEffect, PathFillType, Point,
    RSXform, Rect, Surface, TextBlob,
    font_style::{Slant, Weight, Width},
    images,
    surfaces::raster_n32_premul,
    svg::Dom,
    textlayout::{
        Decoration, FontCollection, ParagraphBuilder, ParagraphStyle, TextDecoration,
        TextDecorationMode, TextStyle,
    },
};

pub struct SkiaBackend {
    surface: RefCell<Surface>,

    font_collection: RefCell<FontCollection>,
    fonts_loaded: Cell<bool>,

    pivot: Cell<(f32, f32)>,
    scale: Cell<f32>,
    translate_x: Cell<f32>,
    translate_y: Cell<f32>,
}

unsafe impl Send for SkiaBackend {}
unsafe impl Sync for SkiaBackend {}

impl BackendTrait for SkiaBackend {
    fn clear(&self) {
        let mut surface = self.surface.borrow_mut();
        let canvas = surface.canvas();

        canvas.clear(Color::TRANSPARENT);
    }

    fn render(&self, node: &RenderNode) -> Option<primitives::Rect> {
        // TODO: fix this trick
        if !self.fonts_loaded.get() {
            self.font_collection
                .borrow_mut()
                .set_default_font_manager(FontMgr::default(), None);
            self.fonts_loaded.set(true);
        }

        let mut surface = self.surface.borrow_mut();

        let canvas = surface.canvas();

        canvas.save();

        canvas.translate((self.pivot.get().0, self.pivot.get().1));

        let scale = self.scale.get();
        canvas.scale((scale, scale));

        canvas.translate((
            self.translate_x.get() / scale,
            self.translate_y.get() / scale,
        ));

        let bounds = match node {
            RenderNode::Point((opacity, node)) => render_point(canvas, node, *opacity),
            RenderNode::Line((opacity, node)) => render_line(canvas, node, *opacity),
            RenderNode::Block((opacity, node)) => render_block(canvas, node, *opacity),
            RenderNode::Label((opacity, node)) => {
                render_label(canvas, node, &self.font_collection.borrow(), *opacity)
            }
            RenderNode::Raster((opacity, node)) => render_raster(canvas, node, *opacity),
        }
        .map(|bounds| {
            primitives::Rect::new(
                primitives::Point::new(bounds.left as f64, bounds.top as f64),
                primitives::Point::new(bounds.right as f64, bounds.bottom as f64),
            )
        });

        canvas.restore();

        bounds
    }

    fn scale(&self, scale: f64) {
        self.scale.set(scale as f32);
    }

    fn set_pivot(&self, x: f64, y: f64) {
        self.pivot.set((x as f32, y as f32));
    }

    fn snapshot(&self, bounds: Option<primitives::Rect>) -> Option<Vec<u8>> {
        let mut surface = self.surface.borrow_mut();

        let (width, height, src_x, src_y) = if let Some(bounds) = bounds {
            (
                // TODO: handle rounding?
                bounds.width() as i32,
                bounds.height() as i32,
                bounds.min().x as i32,
                bounds.min().y as i32,
            )
        } else {
            (surface.width(), surface.height(), 0, 0)
        };

        let image_info = ImageInfo::new(
            (width, height),
            ColorType::RGBA8888,
            AlphaType::Premul,
            None,
        );

        let mut bytes = vec![0u8; (width * height * 4).max(0) as usize];

        // TODO: use peek_pixels directly
        let ok = surface.read_pixels(
            &image_info,
            &mut bytes,
            image_info.min_row_bytes(),
            (src_x, src_y),
        );

        ok.then_some(bytes)
    }

    fn translate(&self, x: f64, y: f64) {
        self.translate_x.set(x as f32);
        self.translate_y.set(y as f32);
    }
}

impl SkiaBackend {
    pub fn new(width: i32, height: i32) -> Self {
        let surface = raster_n32_premul((width.max(1), height.max(1))).unwrap();
        let surface = RefCell::new(surface);

        let font_collection = FontCollection::new();
        let font_collection = RefCell::new(font_collection);

        SkiaBackend {
            surface,
            font_collection,
            fonts_loaded: Cell::new(false),
            pivot: Cell::new((0.0, 0.0)),
            scale: Cell::new(1.0),
            translate_x: Cell::new(0.0),
            translate_y: Cell::new(0.0),
        }
    }
}

fn default_paint() -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(false);
    paint
}

fn mixed_opacity(opacity: f64, alpha: u8) -> f64 {
    (opacity.clamp(0.0, 1.0) * alpha as f64) / 255.0
}

fn paint_from_block_style(style: &BlockStyle, opacity: f64) -> Paint {
    let mut opacity = opacity;
    let BlockStyle { extend_rule, fill } = style;

    let mut paint = default_paint();
    paint.set_style(PaintStyle::Fill);

    match fill {
        fill::Fill::Color(color) => {
            paint.set_color(Color::from_rgb(color.r, color.g, color.b));
            opacity = mixed_opacity(opacity, color.a);
        }
        fill::Fill::Pattern(pattern) => match pattern {
            pattern::Pattern::Svg { .. } => {}
            _ => {}
        },
    };

    paint.set_alpha_f(opacity as f32);
    paint
}

fn paint_from_line_style(style: &LineStyle, opacity: f64) -> Paint {
    let mut opacity = opacity;
    let LineStyle {
        dash_array,
        dash_offset,
        fill,
        line_cap,
        line_join,
        width,
    } = style;

    let mut paint = default_paint();
    paint.set_style(PaintStyle::Stroke);

    let dash_len = if dash_array.len() % 2 == 1 {
        dash_array.len() * 2
    } else {
        dash_array.len()
    };

    let intervals = dash_array
        .iter()
        .cycle()
        .take(dash_len)
        .map(|&v| v as f32)
        .collect::<Vec<f32>>();
    paint.set_path_effect(PathEffect::dash(&intervals, *dash_offset as f32));

    match fill {
        fill::Fill::Color(color) => {
            paint.set_color(Color::from_rgb(color.r, color.g, color.b));
            opacity = mixed_opacity(opacity, color.a);
        }
        fill::Fill::Pattern(pattern) => match pattern {
            pattern::Pattern::Svg { .. } => {}
            _ => {}
        },
    };

    match line_cap {
        line::LineCap::Butt => paint.set_stroke_cap(PaintCap::Butt),
        line::LineCap::Round => paint.set_stroke_cap(PaintCap::Round),
        line::LineCap::Square => paint.set_stroke_cap(PaintCap::Square),
    };
    match line_join {
        line::LineJoin::Bevel => paint.set_stroke_join(PaintJoin::Bevel),
        line::LineJoin::Miter(limit) => {
            paint.set_stroke_join(PaintJoin::Miter);
            paint.set_stroke_miter(*limit as f32)
        }
        line::LineJoin::Round => paint.set_stroke_join(PaintJoin::Round),
    };

    paint.set_stroke_width(*width as f32);

    paint.set_alpha_f(opacity as f32);
    paint
}

fn path_to_skpath(path: &primitives::Line) -> Path {
    let mut points = path.points();
    let Some(start_point) = points.next() else {
        return Path::new();
    };

    let mut path_builder = PathBuilder::default();
    path_builder.move_to(point_to_skpoint(start_point));

    while let Some(point) = points.next() {
        path_builder.line_to(point_to_skpoint(point));
    }

    Path::from(path_builder)
}

fn point_to_skpoint<P>(point: P) -> Point
where
    P: Into<primitives::Point>,
{
    let point = point.into();
    Point::new(point.x() as f32, point.y() as f32)
}

fn render_block(canvas: &Canvas, node: &BlockNode, opacity: f64) -> Option<Rect> {
    let BlockNode { shape, style } = node;

    let exterior = shape.exterior();
    if exterior.0.len() < 2 {
        return None;
    }

    let paint = paint_from_block_style(style, opacity);

    let mut points = exterior.points();
    let start_point = points.next().unwrap();

    let mut path_builder = PathBuilder::default();
    path_builder
        .set_fill_type(PathFillType::EvenOdd)
        .move_to(point_to_skpoint(start_point));

    while let Some(point) = points.next() {
        path_builder.line_to(point_to_skpoint(point));
    }

    let interiors = shape.interiors();
    for interior in interiors {
        let mut points = interior.points();
        let start_point = points.next().unwrap();

        path_builder.move_to(point_to_skpoint(start_point));

        while let Some(point) = points.next() {
            path_builder.line_to(point_to_skpoint(point));
        }
    }

    let path = Path::from(path_builder);

    canvas.draw_path(&path, &paint);

    Some(*path.bounds())
}

fn render_label(
    canvas: &Canvas,
    node: &LabelNode,
    font_collection: &FontCollection,
    opacity: f64,
) -> Option<Rect> {
    let style = &node.style;

    let font = &style.font;
    let weight = match font.weight {
        font::FontWeight::Bold => Weight::BOLD,
        font::FontWeight::Normal => Weight::NORMAL,
        font::FontWeight::Thin => Weight::THIN,
    };
    let slant = match font.slant {
        font::FontSlant::Italic => Slant::Italic,
        font::FontSlant::Normal => Slant::Upright,
        font::FontSlant::Oblique => Slant::Oblique,
    };
    let font_style = FontStyle::new(weight, Width::NORMAL, slant);

    let color = Color::from_rgb(style.fill.r, style.fill.g, style.fill.b);

    let mut paint = default_paint();
    paint.set_color(color);
    paint.set_alpha_f(mixed_opacity(opacity, style.fill.a) as f32);

    // TODO: stroke
    let mut text_style = TextStyle::default();
    text_style
        .set_font_families(&[&font.family])
        .set_font_size(font.size as f32)
        .set_font_style(font_style)
        .set_letter_spacing(style.letter_spacing as f32)
        .set_foreground_paint(&paint);

    let mut ty = TextDecoration::NO_DECORATION;
    if style.decoration.line_through {
        ty = ty.union(TextDecoration::LINE_THROUGH);
    }
    if style.decoration.overline {
        ty = ty.union(TextDecoration::OVERLINE);
    }
    if style.decoration.underline {
        ty = ty.union(TextDecoration::UNDERLINE);
    }
    let decoration = Decoration {
        ty,
        // TODO: Setting to the default decoration mode `TextDecorationMode::Gaps`,
        // will not render the underline if `TextDecoration::UNDERLINE` is the
        // only decoration. Seems like a bug with Skia??
        mode: TextDecorationMode::Through,
        color,
        ..Default::default()
    };
    text_style.set_decoration(&decoration);

    let mut builder = ParagraphBuilder::new(&ParagraphStyle::default(), font_collection);
    builder.push_style(&text_style);
    builder.add_text(node.text.clone());

    let mut paragraph = builder.build();
    paragraph.layout(f32::MAX);

    let bounds = match &node.position {
        LabelRenderPosition::Follow {
            path,
            offset,
            rotate,
        } => {
            let path = path_to_skpath(&path);

            let mut iter = ContourMeasureIter::new(&path, false, None);
            let Some(measure) = iter.next() else {
                return None;
            };

            paragraph.visit(|_, info| {
                let Some(info) = info else {
                    return;
                };

                let glyphs = info.glyphs();
                if glyphs.is_empty() {
                    return;
                }

                let positions = info.positions();

                let mut widths = vec![0.0; glyphs.len()];
                info.font().get_widths(glyphs, &mut widths);

                let mut transforms = Vec::with_capacity(glyphs.len());

                for i in 0..glyphs.len() {
                    let glyph_center = positions[i].x + widths[i] * 0.5;

                    if let Some((pos, tangent)) =
                        measure.pos_tan(glyph_center + i as f32 * 10.0 + offset.x().max(0.0) as f32)
                    {
                        let (cos, sin) = if *rotate {
                            (tangent.x, tangent.y)
                        } else {
                            (1.0, 0.0)
                        };

                        let anchor_x = widths[i] * 0.5;
                        let anchor_y = positions[i].y - offset.y() as f32;

                        let tx = pos.x - (cos * anchor_x - sin * anchor_y);
                        let ty = pos.y - (sin * anchor_x + cos * anchor_y);

                        transforms.push(RSXform::new(cos, sin, Point::new(tx, ty)));
                    } else {
                        break;
                    }
                }

                if let Some(blob) =
                    TextBlob::from_rsxform(&glyphs[..transforms.len()], &transforms, info.font())
                {
                    canvas.draw_text_blob(&blob, (0.0, 0.0), &paint);
                }
            });

            *path.bounds()
        }
        LabelRenderPosition::Static(position) => {
            let position = (position.x() as f32, position.y() as f32);

            paragraph.paint(canvas, position);

            let width = paragraph.longest_line();
            let height = paragraph.height();

            Rect::from_point_and_size(position, (width, height))
        }
    };

    Some(bounds)
}

fn render_line(canvas: &Canvas, node: &LineNode, opacity: f64) -> Option<Rect> {
    let LineNode { path, style } = node;

    if path.points().count() < 2 {
        return None;
    }

    let paint = paint_from_line_style(style, opacity);
    let path = path_to_skpath(path);
    canvas.draw_path(&path, &paint);

    Some(*path.bounds())
}

fn render_point(canvas: &Canvas, node: &PointNode, opacity: f64) -> Option<Rect> {
    let PointNode {
        position,
        style: PointStyle { pattern },
    } = node;

    match pattern {
        pattern::Pattern::Circle { radius, color } => {
            let mut paint = default_paint();
            paint.set_color(Color::from_rgb(color.r, color.g, color.b));
            paint.set_alpha_f(mixed_opacity(opacity, color.a) as f32);

            let center = point_to_skpoint(*position);
            let radius = *radius as f32;
            canvas.draw_circle(center, radius, &paint);

            Some(Rect::new(
                center.x - radius,
                center.y - radius,
                center.x + radius,
                center.y + radius,
            ))
        }
        pattern::Pattern::Svg {
            source,
            pivot,
            width,
            height,
        } => {
            // TODO caching
            let Ok(mut dom) = Dom::from_str(source, FontMgr::empty()) else {
                log::warn!("Failed to parse SVG source: {}", source);
                return None;
            };

            let root = dom.root();

            // TODO: apply size and pivot
            if let Some(rect) = root.view_box() {
                dom.set_container_size(rect.size());
            }

            // TODO: apply alpha
            let width = root.width().value;
            let height = root.height().value;
            let top_left = point_to_skpoint(
                *position - primitives::Point::new((width * 0.5) as f64, (height * 0.5) as f64),
            );
            canvas.translate(top_left);
            dom.render(canvas);

            Some(Rect::new(
                top_left.x,
                top_left.y,
                top_left.x + width,
                top_left.y + height,
            ))
        }
    }
}

fn render_raster(canvas: &Canvas, node: &RasterNode, opacity: f64) -> Option<Rect> {
    let RasterNode { bounds, data } = node;

    let pixels = unsafe { Data::new_bytes(&data) };
    let Some(image) = images::raster_from_data(
        &ImageInfo::new(
            (bounds.width() as i32, bounds.height() as i32),
            ColorType::RGBA8888,
            AlphaType::Premul,
            None,
        ),
        pixels,
        bounds.width() as usize * 4,
    ) else {
        log::warn!("Failed to create image from raster data");
        return None;
    };

    let top_left = bounds.min();
    let bounds = Rect::new(
        bounds.min().x as f32,
        bounds.min().y as f32,
        bounds.max().x as f32,
        bounds.max().y as f32,
    );

    let mut paint = default_paint();
    paint.set_alpha_f(opacity.clamp(0.0, 1.0) as f32);

    canvas.draw_image(image, point_to_skpoint(top_left), Some(&paint));

    Some(bounds)
}
