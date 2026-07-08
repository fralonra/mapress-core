use std::{cell::RefCell, rc::Rc};

use mapress_cartographer::{
    backend::BackendTrait,
    ir::{
        BlockNode, LabelNode, LineNode, LineStyle, PointNode, PointStyle, RasterNode, RenderNode,
    },
};
use mapress_core::{
    primitives,
    styles::{fill, line, pattern},
};
use skia_safe::{
    AlphaType, Color, ColorType, Data, FontMgr, ImageInfo, Paint, PaintCap, PaintJoin, Path,
    PathBuilder, PathEffect, Point, Rect, Surface, images, surfaces::raster_n32_premul, svg::Dom,
};

pub struct SkiaBackend {
    surface: Rc<RefCell<Surface>>,
}

unsafe impl Send for SkiaBackend {}
unsafe impl Sync for SkiaBackend {}

impl BackendTrait for SkiaBackend {
    // fn bounding_box(&self, node: &RenderNode) -> primitives::Rect {
    //     todo!()
    // }

    fn render(&self, node: &RenderNode) -> Option<primitives::Rect> {
        match node {
            RenderNode::Point(node) => self.render_point(node),
            RenderNode::Line(node) => self.render_line(node),
            RenderNode::Block(node) => self.render_block(node),
            RenderNode::Label(node) => self.render_label(node),
            RenderNode::Raster(node) => self.render_raster(node),
        }
        .map(|bounds| {
            primitives::Rect::new(
                primitives::Point::new(bounds.left as f64, bounds.top as f64),
                primitives::Point::new(bounds.right as f64, bounds.bottom as f64),
            )
        })
    }

    fn snapshot(&self, bounds: Option<primitives::Rect>) -> Option<Vec<u8>> {
        let mut surface = self.surface.borrow_mut();

        let (width, height, src_x, src_y) = if let Some(bounds) = bounds {
            (
                // TODO: fix this
                bounds.width().max(surface.width() as f64) as i32,
                bounds.height().max(surface.height() as f64) as i32,
                bounds.min().x.max(surface.width() as f64) as i32,
                bounds.min().y.max(surface.height() as f64) as i32,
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
}

impl SkiaBackend {
    pub fn new(width: i32, height: i32) -> Self {
        let surface = raster_n32_premul((width.max(1), height.max(1))).unwrap();
        let surface = Rc::new(RefCell::new(surface));

        SkiaBackend { surface }
    }

    pub fn clear(&self) {
        let mut surface = self.surface.borrow_mut();
        let canvas = surface.canvas();

        canvas.clear(Color::TRANSPARENT);
    }

    fn render_block(&self, node: &BlockNode) -> Option<Rect> {
        todo!()
    }

    fn render_label(&self, node: &LabelNode) -> Option<Rect> {
        todo!()
    }

    fn render_line(&self, node: &LineNode) -> Option<Rect> {
        let LineNode { path, style } = node;

        if path.points().count() < 2 {
            return None;
        }

        let mut surface = self.surface.borrow_mut();
        let canvas = surface.canvas();
        canvas.save();

        let paint = paint_from_line_style(style);

        let mut points = path.points();
        let start_point = points.next().unwrap();

        let mut path_builder = PathBuilder::new();
        path_builder.move_to(point_to_skpoint(start_point));

        while let Some(point) = points.next() {
            path_builder.line_to(point_to_skpoint(point));
        }

        let path = Path::from(path_builder);

        canvas.draw_path(&path, &paint);
        canvas.restore();

        Some(*path.bounds())
    }

    fn render_point(&self, node: &PointNode) -> Option<Rect> {
        let PointNode {
            position,
            style: PointStyle { pattern },
        } = node;

        match pattern {
            pattern::Pattern::Circle { radius, color } => {
                let mut surface = self.surface.borrow_mut();
                let canvas = surface.canvas();

                let mut paint = default_paint();
                paint.set_color(Color::from_rgb(color.r, color.g, color.b));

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
                let Ok(dom) = Dom::from_str(source, FontMgr::empty()) else {
                    log::warn!("Failed to parse SVG source: {}", source);
                    return None;
                };
                // let Some(path) = Path::from_svg(source) else {
                //     log::warn!("Failed to parse SVG source: {}", source);
                //     return None;
                // };

                let mut surface = self.surface.borrow_mut();
                let canvas = surface.canvas();

                canvas.save();
                // TODO: apply size and pivot
                let top_left = point_to_skpoint(*position - *pivot);
                canvas.translate(top_left);
                // canvas.draw_path(&path, &default_paint());
                dom.render(canvas);

                canvas.restore();

                // TODO: fix this
                let root = dom.root();
                let x = root.x().value;
                let y = root.y().value;
                // Some(Rect::new(
                //     x,
                //     y,
                //     x + root.width().value,
                //     y + root.height().value,
                // ))
                log::debug!(
                    "tl {:?} root {} {} {:?} {:?}",
                    top_left,
                    x,
                    y,
                    root.width(),
                    root.height()
                );
                Some(Rect::new(
                    top_left.x,
                    top_left.y,
                    top_left.x + root.width().value,
                    top_left.y + root.height().value,
                ))
            }
        }
    }

    fn render_raster(&self, node: &RasterNode) -> Option<Rect> {
        let RasterNode { rect, data } = node;

        let mut surface = self.surface.borrow_mut();
        let canvas = surface.canvas();

        let Some(image) = images::raster_from_data(
            &ImageInfo::new(
                (rect.width() as i32, rect.height() as i32),
                ColorType::RGBA8888,
                AlphaType::Premul,
                None,
            ),
            Data::new_copy(data),
            rect.width() as usize * 4,
        ) else {
            log::warn!("Failed to create image from raster data");
            return None;
        };

        let topleft = rect.min();
        let bounds = Rect::from(image.bounds());

        canvas.draw_image(image, point_to_skpoint(topleft), None);

        Some(bounds)
    }
}

fn default_paint() -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(false);
    paint
}

fn paint_from_line_style(style: &LineStyle) -> Paint {
    let LineStyle {
        dash_array,
        dash_offset,
        fill,
        line_cap,
        line_join,
        width,
    } = style;

    let mut paint = default_paint();
    paint.set_path_effect(PathEffect::dash(
        &dash_array.iter().map(|v| *v as f32).collect::<Vec<f32>>(),
        *dash_offset as f32,
    ));

    match fill {
        fill::Fill::Color(color) => {
            paint.set_color(Color::from_rgb(color.r, color.g, color.b));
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

    paint
}

fn point_to_skpoint<P>(point: P) -> Point
where
    P: Into<primitives::Point>,
{
    let point = point.into();
    Point::new(point.x() as f32, point.y() as f32)
}
