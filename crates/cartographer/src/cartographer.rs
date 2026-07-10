use std::collections::{BTreeMap, HashMap};

use geo::Contains;
use mapress_core::{
    document::Document,
    layer::LayerData,
    primitives::{Point, Rect, rect_zero},
    vector::{
        mark::{LabelPosition, Mark, MarkData, MarkId},
        symbol::SymbolStyle,
    },
};

use crate::{
    backend::BackendTrait,
    common::{
        create_render_node_block, create_render_node_label, create_render_node_line,
        create_render_node_point, create_render_node_raster_from_topo, get_label_render_position,
    },
    hit_test::HitTestResult,
    ir::{LabelRenderPosition, RenderData, RenderLayer},
    resources::Resources,
};

pub struct Cartographer<B: BackendTrait> {
    backend: B,
    render_data: RenderData,

    bboxes: HashMap<MarkId, Rect>,
}

impl<B: BackendTrait> Cartographer<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            render_data: RenderData::default(),
            bboxes: HashMap::default(),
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
            let Some(bounds) = self.bboxes.get(&mark_id) else {
                continue;
            };

            if bbox.width() == 0.0 || bbox.height() == 0.0 {
                bbox = *bounds;
                continue;
            }

            bbox.set_min(Point::new(
                bbox.min().x.min(bounds.min().x),
                bbox.min().y.min(bounds.min().y),
            ));
            bbox.set_max(Point::new(
                bbox.max().x.max(bounds.max().x),
                bbox.max().y.max(bounds.max().y),
            ));
        }

        bbox
    }

    pub fn draw(&mut self, document: &Document, resources: &Resources) {
        // TODO: retained mode
        self.bboxes.clear();
        self.render_data.clear();

        let mut rasters = vec![];

        let mut point_layer = RenderLayer::default();
        let mut line_layer = RenderLayer::default();
        let mut block_layer = RenderLayer::default();
        let mut label_layer = RenderLayer::default();

        let mut line_layers = BTreeMap::new();

        for layer in document.layers.values() {
            #[cfg(not(feature = "heap_alloc"))]
            if !layer.visible {
                continue;
            }
            #[cfg(feature = "heap_alloc")]
            if !layer.read().visible {
                continue;
            }

            #[cfg(not(feature = "heap_alloc"))]
            let layer_data = &layer.data;
            #[cfg(feature = "heap_alloc")]
            let layer_data = &layer.read().data;

            match layer_data {
                LayerData::Raster(layer) => {
                    let Some(palette) = layer
                        .palette
                        .map(|id| resources.palettes.get(&id))
                        .flatten()
                    else {
                        continue;
                    };

                    #[cfg(feature = "heap_alloc")]
                    let palette = &palette.read();

                    let node = create_render_node_raster_from_topo(
                        Rect::new((0.0, 0.0), (document.size.0 as f64, document.size.1 as f64)),
                        &layer.data,
                        palette,
                    );
                    rasters.push(node);
                }
                LayerData::Vector(layer) => {
                    let symbol_collection = &resources.symbol_collection;

                    for mark in layer.marks.values() {
                        #[cfg(feature = "heap_alloc")]
                        let mark = &mark.read();

                        match &mark.data {
                            MarkData::Point { geo, symbol, label } => {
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

                                            let node = create_render_node_point(*geo, element);
                                            point_layer.add_node(node, mark.id);
                                        }
                                    }

                                    if let Some(label) = label {
                                        let node = create_render_node_label(
                                            label.text.clone(),
                                            get_label_render_position(
                                                &label.position,
                                                Some(mark.id),
                                            ),
                                            symbol.label_style.clone(),
                                        );
                                        label_layer.add_node(node, mark.id);
                                    }
                                }
                            }
                            MarkData::Line {
                                geo,
                                symbol,
                                config,
                                label,
                                ..
                            } => {
                                if let Some(symbol) = symbol
                                    .as_ref()
                                    .and_then(|symbol| symbol_collection.find_symbol(symbol))
                                {
                                    let layer = config
                                        .as_ref()
                                        .map(|config| config.layer)
                                        .unwrap_or_default();
                                    let layers = line_layers.entry(layer).or_insert((
                                        RenderLayer::default(),
                                        RenderLayer::default(),
                                    ));

                                    #[cfg(feature = "heap_alloc")]
                                    let symbol = &symbol.read();

                                    if let SymbolStyle::Line { elements } = &symbol.style {
                                        for element in elements {
                                            #[cfg(feature = "heap_alloc")]
                                            let element = &element.read();

                                            let (stroke_nodes, fill_nodes) =
                                                create_render_node_line(geo.clone(), element);
                                            layers.0.add_nodes(stroke_nodes, mark.id);
                                            layers.1.add_nodes(fill_nodes, mark.id);
                                        }
                                    }

                                    if let Some(label) = label {
                                        let node = create_render_node_label(
                                            label.text.clone(),
                                            get_label_render_position(
                                                &label.position,
                                                Some(mark.id),
                                            ),
                                            symbol.label_style.clone(),
                                        );
                                        label_layer.add_node(node, mark.id);
                                    }
                                }
                            }
                            MarkData::Block {
                                geo, symbol, label, ..
                            } => {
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

                                            let node =
                                                create_render_node_block(geo.clone(), element);
                                            block_layer.add_nodes(node, mark.id);
                                        }
                                    }

                                    if let Some(label) = label {
                                        let node = create_render_node_label(
                                            label.text.clone(),
                                            get_label_render_position(
                                                &label.position,
                                                Some(mark.id),
                                            ),
                                            symbol.label_style.clone(),
                                        );
                                        label_layer.add_node(node, mark.id);
                                    }
                                }
                            }
                            MarkData::Label(label) => {
                                if let Some(style) = &label.style {
                                    let position = match &label.position {
                                        LabelPosition::Align(_) => {
                                            LabelRenderPosition::Static(Point::default())
                                        }
                                        LabelPosition::Static(point) => {
                                            LabelRenderPosition::Static(*point)
                                        }
                                        LabelPosition::Follow(path) => {
                                            LabelRenderPosition::Follow(path.clone())
                                        }
                                    };

                                    let node = create_render_node_label(
                                        label.text.clone(),
                                        position,
                                        style.clone(),
                                    );
                                    label_layer.add_node(node, mark.id);
                                }
                            }
                        }
                    }
                }
            }
        }

        while let Some((_, (backgrounds, foregrounds))) = line_layers.pop_first() {
            line_layer.merge(backgrounds);
            line_layer.merge(foregrounds);
        }

        self.render_data.add_layer(block_layer);
        self.render_data.add_layer(line_layer);
        self.render_data.add_layer(point_layer);
        self.render_data.add_layer(label_layer);

        for node in &rasters {
            self.backend.render(node);
        }

        for layer in self.render_data.layers() {
            for (mark_id, nodes) in layer.nodes() {
                let mut bbox = rect_zero();

                for node in nodes {
                    let Some(bounds) = self.backend.render(node) else {
                        continue;
                    };

                    if bbox.width() == 0.0 || bbox.height() == 0.0 {
                        bbox = bounds;
                        continue;
                    }

                    bbox.set_min(Point::new(
                        bbox.min().x.min(bounds.min().x),
                        bbox.min().y.min(bounds.min().y),
                    ));
                    bbox.set_max(Point::new(
                        bbox.max().x.max(bounds.max().x),
                        bbox.max().y.max(bounds.max().y),
                    ));
                }

                self.bboxes.insert(*mark_id, bbox);
            }
        }
    }

    pub fn hit_test(&self, point: Point) -> Option<HitTestResult> {
        for (mark_id, bounds) in &self.bboxes {
            if bounds.contains(&point) {
                return Some(HitTestResult {
                    mark: *mark_id,
                    bounds: *bounds,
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
        todo!()
    }
}
