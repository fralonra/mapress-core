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
    AlphaType, Color, ColorType, Data, FontMgr, ImageInfo, Paint, PaintCap, PaintJoin, PathEffect,
    Rect, Surface, images, surfaces::raster_n32_premul, svg::Dom,
};

pub struct SkiaBackend {
    surface: Rc<RefCell<Surface>>,
}

unsafe impl Send for SkiaBackend {}
unsafe impl Sync for SkiaBackend {}

impl BackendTrait for SkiaBackend {
    fn bounding_box(&self, nodes: Vec<RenderNode>) -> primitives::Rect {
        todo!()
    }

    fn render(&self, node: &RenderNode) {
        match node {
            RenderNode::Point(node) => self.render_point(node),
            RenderNode::Line(node) => self.render_line(node),
            RenderNode::Block(node) => self.render_block(node),
            RenderNode::Label(node) => self.render_label(node),
            RenderNode::Raster(node) => self.render_raster(node),
        }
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

    pub fn test(&self) {
        let mut surface = self.surface.borrow_mut();
        let canvas = surface.canvas();

        let mut paint = default_paint();
        paint.set_color(Color::BLACK);
        paint.set_stroke_width(1.0);

        let rect = Rect::from_xywh(200.0, 20.0, 50.0, 50.0);

        canvas.draw_rect(rect, &paint);
    }

    fn render_block(&self, node: &BlockNode) {
        todo!()
    }

    fn render_label(&self, node: &LabelNode) {
        todo!()
    }

    fn render_line(&self, node: &LineNode) {
        let LineNode {
            path,
            style:
                LineStyle {
                    dash_array,
                    dash_offset,
                    fill,
                    line_cap,
                    line_join,
                    width,
                },
        } = node;

        let mut surface = self.surface.borrow_mut();
        let canvas = surface.canvas();

        canvas.save();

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

        canvas.restore();
    }

    fn render_point(&self, node: &PointNode) {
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

                canvas.draw_circle(
                    (position.x() as f32, position.y() as f32),
                    *radius as f32,
                    &paint,
                );
            }
            pattern::Pattern::Svg {
                source,
                pivot,
                width,
                height,
            } => {
                let Ok(dom) = Dom::from_str(source, FontMgr::empty()) else {
                    log::warn!("Failed to parse SVG source: {}", source);
                    return;
                };

                let mut surface = self.surface.borrow_mut();

                // TODO: apply size and pivot
                dom.render(&surface.canvas());
            }
        }
    }

    fn render_raster(&self, node: &RasterNode) {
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
            return;
        };

        let topleft = rect.min();
        canvas.draw_image(image, (topleft.x as f32, topleft.y as f32), None);
    }
}

fn default_paint() -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(false);
    paint
}
