use std::collections::BTreeMap;

use geo::{Contains, Distance, Euclidean, Geometry, RectOps};
use indexmap::IndexMap;
use mapress_core::{
    document::Document,
    layer::{Layer, LayerData},
    primitives::{Point, Rect, rect_zero},
    resource_manager::ResourceManager,
    styles::label::LabelStyle,
    vector::{
        mark::{
            ExternalType, Label, LabelAlign, LabelOrientation, LabelPosition, Mark, MarkData,
            MarkId,
        },
        symbol::SymbolStyle,
    },
};
use mapress_resources::Resources;
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    backend::BackendTrait,
    common::{
        create_render_node_block, create_render_node_external_from_image, create_render_node_label,
        create_render_node_line, create_render_node_point, create_render_node_raster_from_topo,
    },
    hit_test::{HitTestResult, HitTestShape},
    ir::{LabelRenderPosition, RenderData, RenderLayer, RenderNode},
};

pub struct Cartographer<B: BackendTrait> {
    backend: B,
    rasters: Vec<RenderNode>,
    render_data: RenderData,

    geos: BTreeMap<MarkId, HitTestShape>,
}

impl<B: BackendTrait> Cartographer<B> {
    pub fn new(backend: B) -> Self {
        Cartographer {
            backend,
            rasters: vec![],
            render_data: RenderData::default(),
            geos: BTreeMap::default(),
        }
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    pub fn bounding_box<I>(&self, marks: I) -> Rect
    where
        I: IntoIterator<Item = MarkId>,
    {
        let mut bbox = rect_zero();
        for mark_id in marks.into_iter() {
            let Some(shape) = self.geos.get(&mark_id) else {
                continue;
            };

            let bounds = shape.bounds;
            if bbox.width() == 0.0 || bbox.height() == 0.0 {
                bbox = bounds;
                continue;
            }

            bbox = bbox.rect_union(bounds);
        }

        bbox
    }

    pub fn hit_test(&self, point: Point, tolerance: f64) -> Option<HitTestResult> {
        for (mark_id, shape) in self.geos.iter().rev() {
            if shape.bounds.contains(&point) {
                let mut matched = true;

                if let Some(geo) = &shape.extra_geo {
                    matched = match geo {
                        Geometry::LineString(geo) => {
                            Euclidean.distance_within(&point, geo, tolerance)
                        }
                        Geometry::Polygon(geo) => Euclidean.distance_within(&point, geo, tolerance),
                        _ => false,
                    };
                }

                if !matched {
                    if let Some(label_bounds) = &shape.label_bounds {
                        matched = label_bounds.contains(&point);
                    }
                }

                if !matched {
                    continue;
                }

                return Some(HitTestResult {
                    mark: *mark_id,
                    bounds: shape.bounds,
                });
            }
        }

        None
    }

    pub fn hit_test_with_skip<I>(&self, point: Point, skip_marks: I) -> Option<HitTestResult>
    where
        I: IntoIterator<Item = Mark>,
    {
        todo!()
    }

    pub fn hit_test_many(&self, rect: Rect) -> Vec<HitTestResult> {
        let mut ids = vec![];

        for (mark_id, shape) in &self.geos {
            if rect.contains(&shape.bounds) {
                ids.push(HitTestResult {
                    mark: *mark_id,
                    bounds: shape.bounds,
                });
            }
        }

        ids
    }

    pub fn layout(
        &mut self,
        document: &Document,
        rm: &ResourceManager,
        global_resources: &Resources,
    ) {
        // TODO: retained mode
        self.geos.clear();
        self.rasters.clear();
        self.render_data.clear();

        let mut point_layer = RenderLayer::default();
        let mut block_layer = RenderLayer::default();
        let mut label_layer = RenderLayer::default();
        let mut raster_layer = RenderLayer::default();

        let mut line_layers = Vec::with_capacity(document.layers.len());

        // Create nodes, except for labels
        // Pre-calculate bounds
        iter_layers(&document.layers, |opacity, layer_data| {
            let mut line_backgrounds = RenderLayer::default();
            let mut line_foregrounds = RenderLayer::default();

            match layer_data {
                LayerData::Raster(layer) => {
                    let Some(palette) = layer
                        .palette
                        .map(|id| global_resources.palettes().get(&id))
                        .flatten()
                    else {
                        return;
                    };

                    #[cfg(feature = "heap_alloc")]
                    let palette = &palette.read();

                    let mut nodes = create_render_node_raster_from_topo(
                        Rect::new((0.0, 0.0), (document.size.0 as f64, document.size.1 as f64)),
                        &layer.data,
                        palette,
                        opacity,
                    );
                    self.rasters.append(&mut nodes);
                }
                LayerData::Vector(layer) => {
                    let symbol_collection = global_resources.symbol_collection();

                    for mark in layer.marks.values() {
                        #[cfg(feature = "heap_alloc")]
                        let mark = &mark.read();

                        match &mark.data {
                            MarkData::Point { geo, symbol, .. } => {
                                if let Some(symbol) = symbol
                                    .as_ref()
                                    .and_then(|symbol| symbol_collection.find_symbol(symbol))
                                {
                                    #[cfg(feature = "heap_alloc")]
                                    let symbol = &symbol.read();

                                    if let SymbolStyle::Point { elements } = &symbol.style {
                                        for element in elements {
                                            #[cfg(feature = "heap_alloc")]
                                            let element = &element.read();

                                            let node =
                                                create_render_node_point(*geo, element, opacity);
                                            self.layout_mark(mark, &node, false);

                                            point_layer.add_node(node, mark.id);
                                        }
                                    }
                                }
                            }
                            MarkData::Line { geo, symbol, .. } => {
                                if let Some(symbol) = symbol
                                    .as_ref()
                                    .and_then(|symbol| symbol_collection.find_symbol(symbol))
                                {
                                    #[cfg(feature = "heap_alloc")]
                                    let symbol = &symbol.read();

                                    if let SymbolStyle::Line { elements } = &symbol.style {
                                        for element in elements {
                                            #[cfg(feature = "heap_alloc")]
                                            let element = &element.read();

                                            let (stroke_nodes, fill_nodes) =
                                                create_render_node_line(
                                                    geo.clone(),
                                                    element,
                                                    opacity,
                                                );

                                            for node in &stroke_nodes {
                                                self.layout_mark(mark, node, false);
                                            }

                                            for node in &fill_nodes {
                                                self.layout_mark(mark, node, false);
                                            }

                                            line_backgrounds.add_nodes(stroke_nodes, mark.id);
                                            line_foregrounds.add_nodes(fill_nodes, mark.id);
                                        }
                                    }
                                }
                            }
                            MarkData::Block { geo, symbol, .. } => {
                                if let Some(symbol) = symbol
                                    .as_ref()
                                    .and_then(|symbol| symbol_collection.find_symbol(symbol))
                                {
                                    #[cfg(feature = "heap_alloc")]
                                    let symbol = &symbol.read();

                                    if let SymbolStyle::Block { elements } = &symbol.style {
                                        for element in elements {
                                            #[cfg(feature = "heap_alloc")]
                                            let element = &element.read();

                                            let nodes = create_render_node_block(
                                                geo.clone(),
                                                element,
                                                opacity,
                                            );

                                            for node in &nodes {
                                                self.layout_mark(mark, node, false);
                                            }

                                            block_layer.add_nodes(nodes, mark.id);
                                        }
                                    }
                                }
                            }
                            MarkData::External(external) => match external.ty {
                                ExternalType::Image(point) => {
                                    if let Some(image) = rm.get_external_image(external.id) {
                                        let bounds = Rect::new(
                                            point,
                                            (
                                                point.x() + image.width as f64,
                                                point.y() + image.height as f64,
                                            )
                                                .into(),
                                        );
                                        let node = create_render_node_external_from_image(
                                            bounds.clone(),
                                            image.buffer.clone(),
                                            opacity,
                                        );

                                        raster_layer.add_node(node, mark.id);

                                        let shape = HitTestShape {
                                            id: mark.id,
                                            bounds,
                                            extra_geo: None,
                                            label_bounds: None,
                                        };
                                        self.geos.insert(mark.id, shape);
                                    }
                                }
                            },
                            _ => {}
                        }
                    }
                }
            }

            if !line_backgrounds.is_empty() || !line_foregrounds.is_empty() {
                line_layers.push((line_backgrounds, line_foregrounds));
            }
        });

        // Create label nodes
        iter_layers(&document.layers, |opacity, layer_data| match layer_data {
            LayerData::Vector(layer) => {
                let symbol_collection = global_resources.symbol_collection();

                for mark in layer.marks.values() {
                    #[cfg(feature = "heap_alloc")]
                    let mark = &mark.read();

                    match &mark.data {
                        MarkData::Point { symbol, label, .. } => {
                            if let Some(symbol) = symbol
                                .as_ref()
                                .and_then(|symbol| symbol_collection.find_symbol(symbol))
                            {
                                #[cfg(feature = "heap_alloc")]
                                let symbol = &symbol.read();

                                if let Some(label) = label {
                                    #[cfg(feature = "heap_alloc")]
                                    let label = &label.read();

                                    if label.text.is_empty() {
                                        return;
                                    }

                                    let node = self.create_render_node_label(
                                        mark.id,
                                        label,
                                        label.style.as_ref().unwrap_or(&symbol.label_style),
                                        opacity,
                                    );
                                    self.layout_mark(mark, &node, true);

                                    label_layer.add_node(node, mark.id);
                                }
                            }
                        }
                        MarkData::Line { symbol, label, .. } => {
                            if let Some(symbol) = symbol
                                .as_ref()
                                .and_then(|symbol| symbol_collection.find_symbol(symbol))
                            {
                                #[cfg(feature = "heap_alloc")]
                                let symbol = &symbol.read();

                                if let Some(label) = label {
                                    #[cfg(feature = "heap_alloc")]
                                    let label = &label.read();

                                    if label.text.is_empty() {
                                        return;
                                    }

                                    let node = self.create_render_node_label(
                                        mark.id,
                                        label,
                                        label.style.as_ref().unwrap_or(&symbol.label_style),
                                        opacity,
                                    );
                                    self.layout_mark(mark, &node, true);

                                    label_layer.add_node(node, mark.id);
                                }
                            }
                        }
                        MarkData::Block { symbol, label, .. } => {
                            if let Some(symbol) = symbol
                                .as_ref()
                                .and_then(|symbol| symbol_collection.find_symbol(symbol))
                            {
                                #[cfg(feature = "heap_alloc")]
                                let symbol = &symbol.read();

                                if let Some(label) = label {
                                    #[cfg(feature = "heap_alloc")]
                                    let label = &label.read();

                                    if label.text.is_empty() {
                                        return;
                                    }

                                    let node = self.create_render_node_label(
                                        mark.id,
                                        label,
                                        label.style.as_ref().unwrap_or(&symbol.label_style),
                                        opacity,
                                    );
                                    self.layout_mark(mark, &node, true);

                                    label_layer.add_node(node, mark.id);
                                }
                            }
                        }
                        MarkData::Label(label) => {
                            #[cfg(feature = "heap_alloc")]
                            let label = &label.read();

                            if label.text.is_empty() {
                                return;
                            }

                            if let Some(style) = &label.style {
                                let node =
                                    self.create_render_node_label(mark.id, label, style, opacity);
                                self.layout_mark(mark, &node, false);

                                label_layer.add_node(node, mark.id);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        });

        // Organise nodes
        self.render_data.add_layer(raster_layer);
        self.render_data.add_layer(block_layer);
        for (backgrounds, foregrounds) in line_layers {
            self.render_data.add_layer(backgrounds);
            self.render_data.add_layer(foregrounds);
        }
        self.render_data.add_layer(point_layer);
        self.render_data.add_layer(label_layer);

        #[cfg(not(feature = "heap_alloc"))]
        type LayerStruct = Layer;
        #[cfg(feature = "heap_alloc")]
        type LayerStruct = std::sync::Arc<parking_lot::RwLock<Layer>>;

        fn iter_layers<F>(layers: &IndexMap<u64, LayerStruct>, mut f: F)
        where
            F: FnMut(f64, &LayerData),
        {
            for layer in layers.values() {
                #[cfg(not(feature = "heap_alloc"))]
                if !layer.visible {
                    continue;
                }
                #[cfg(feature = "heap_alloc")]
                if !layer.read().visible {
                    continue;
                }

                #[cfg(not(feature = "heap_alloc"))]
                let opacity = layer.opacity;
                #[cfg(feature = "heap_alloc")]
                let opacity = layer.read().opacity;

                if opacity <= 0.0 {
                    continue;
                }

                #[cfg(not(feature = "heap_alloc"))]
                let layer_data = &layer.data;
                #[cfg(feature = "heap_alloc")]
                let layer_data = &layer.read().data;

                f(opacity, layer_data);
            }
        }
    }

    pub fn render(&mut self) {
        self.backend.clear();

        // Raster render
        for node in &self.rasters {
            self.backend.render(node);
        }

        // Vector render
        for layer in self.render_data.layers() {
            for (mark_id, nodes) in layer.nodes() {
                for node in nodes {
                    let _ = self.backend.render(node);
                }
            }
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.backend.resize(width, height);
    }

    fn create_render_node_label(
        &self,
        mark_id: MarkId,
        label: &Label,
        style: &LabelStyle,
        opacity: f64,
    ) -> RenderNode {
        let text = match label.orientation {
            LabelOrientation::Horizontal => label.text.clone(),
            LabelOrientation::Vertical => {
                label.text.graphemes(true).collect::<Vec<&str>>().join("\n")
            }
        };

        let offset = label
            .config
            .as_ref()
            .map(|config| config.offset)
            .flatten()
            .unwrap_or_default();

        let position = match &label.position {
            LabelPosition::Align(label_align) => {
                let position = self
                    .geos
                    .get(&mark_id)
                    .map(|shape| {
                        let pseudo_node = create_render_node_label(
                            text.clone(),
                            LabelRenderPosition::Static(Point::default()),
                            style.clone(),
                            opacity,
                        );
                        let Some(label_bounds) = self.backend.render(&pseudo_node) else {
                            return None;
                        };

                        let label_width = label_bounds.width();
                        let label_height = label_bounds.height();

                        let mark_bounds = shape.bounds;
                        let mut bounds = Rect::new((f64::MIN, f64::MIN), (f64::MAX, f64::MAX));

                        match label_align {
                            LabelAlign::Center => {
                                bounds.set_min((
                                    mark_bounds.min().x + (mark_bounds.width() - label_width) * 0.5,
                                    mark_bounds.min().y
                                        + (mark_bounds.height() - label_height) * 0.5,
                                ));
                            }
                            LabelAlign::Left(margin) => {
                                bounds.set_min((
                                    mark_bounds.min().x - margin - label_width,
                                    mark_bounds.min().y
                                        + (mark_bounds.height() - label_height) * 0.5,
                                ));
                            }
                            LabelAlign::Top(margin) => {
                                bounds.set_min((
                                    mark_bounds.min().x + (mark_bounds.width() - label_width) * 0.5,
                                    mark_bounds.min().y - margin - label_height,
                                ));
                            }
                            LabelAlign::Right(margin) => {
                                bounds.set_min((
                                    mark_bounds.max().x + margin,
                                    mark_bounds.min().y
                                        + (mark_bounds.height() - label_height) * 0.5,
                                ));
                            }
                            LabelAlign::Bottom(margin) => {
                                bounds.set_min((
                                    mark_bounds.min().x + (mark_bounds.width() - label_width) * 0.5,
                                    mark_bounds.max().y + margin,
                                ));
                            }
                        }

                        bounds
                            .set_max((bounds.min().x + label_width, bounds.min().y + label_height));

                        Some(Point::new(bounds.min().x, bounds.min().y))
                    })
                    .flatten()
                    .unwrap_or(Point::default());

                let position = position + offset;
                LabelRenderPosition::Static(position)
            }
            LabelPosition::Follow(config) => LabelRenderPosition::Follow {
                path: config.0.clone(),
                offset,
                rotate: config.1,
            },
            LabelPosition::Static(point) => LabelRenderPosition::Static(*point + offset),
        };

        create_render_node_label(text, position, style.clone(), opacity)
    }

    fn layout_mark(&mut self, mark: &Mark, node: &RenderNode, is_attached_label: bool) {
        let Some(bounds) = self.backend.render(node) else {
            return;
        };

        if let Some(shape) = self.geos.get_mut(&mark.id) {
            shape.bounds = shape.bounds.rect_union(bounds);

            if is_attached_label {
                shape.label_bounds = Some(bounds);
            }
        } else {
            let extra_geo = match &mark.data {
                MarkData::Block { geo, .. } => Some(Geometry::Polygon(geo.clone())),
                MarkData::Line { geo, .. } => Some(Geometry::LineString(geo.clone())),
                _ => None,
            };

            let shape = HitTestShape {
                id: mark.id,
                bounds,
                extra_geo,
                label_bounds: None,
            };
            self.geos.insert(mark.id, shape);
        }
    }
}
