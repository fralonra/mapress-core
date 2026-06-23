use std::{collections::BTreeMap, num::NonZero};

use lru::LruCache;
use mapress_core::{
    document::Document,
    layer::LayerData,
    primitives::{Point, Rect},
    styles::label::LabelAlign,
    vector::{
        mark::{Label, LabelPosition, MarkData, MarkId},
        symbol::{Symbol, SymbolCollection, SymbolStyle},
    },
};

use crate::{
    backend::BackendTrait,
    common::{
        create_render_node_block, create_render_node_label, create_render_node_line,
        create_render_node_point, create_render_node_raster_from_topo,
    },
    ir::{LabelRenderPosition, RenderData, RenderLayer, RenderNode},
    resources::Resources,
};

pub struct Cartographer<B: BackendTrait> {
    backend: B,
    rasters: Vec<RenderNode>,
    render_data: RenderData,

    bbox_cache: LruCache<MarkId, Rect>,
}

impl<B: BackendTrait> Cartographer<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            rasters: vec![],
            render_data: Default::default(),
            bbox_cache: LruCache::new(NonZero::new(100).unwrap()),
        }
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    pub fn data(&self) -> &RenderData {
        &self.render_data
    }

    pub fn draw(&mut self, document: &Document, resources: &Resources) {
        self.clear_data();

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

                    self.rasters.push(create_render_node_raster_from_topo(
                        Rect::new((0.0, 0.0), (document.size.0 as f64, document.size.1 as f64)),
                        &layer.data,
                        palette,
                    ));
                }
                LayerData::Vector(layer) => {
                    let symbol_collection = &resources.symbol_collection;

                    for mark in layer.marks.values() {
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

                                            point_layer.add_node(
                                                create_render_node_point(&geo, element),
                                                mark.id,
                                            );
                                        }
                                    }

                                    if let Some(label) = label {
                                        label_layer.add_node(
                                            self.create_render_node_label_with_symbol(
                                                &label,
                                                symbol,
                                                &mark.data,
                                                symbol_collection,
                                            ),
                                            mark.id,
                                        );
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
                                                create_render_node_line(&geo, element);

                                            layers.0.add_nodes(stroke_nodes, mark.id);
                                            layers.1.add_nodes(fill_nodes, mark.id);
                                        }
                                    }

                                    if let Some(label) = label {
                                        label_layer.add_node(
                                            self.create_render_node_label_with_symbol(
                                                &label,
                                                symbol,
                                                &mark.data,
                                                symbol_collection,
                                            ),
                                            mark.id,
                                        );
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

                                            block_layer.add_nodes(
                                                create_render_node_block(&geo, element),
                                                mark.id,
                                            );
                                        }
                                    }

                                    if let Some(label) = label {
                                        label_layer.add_node(
                                            self.create_render_node_label_with_symbol(
                                                &label,
                                                symbol,
                                                &mark.data,
                                                symbol_collection,
                                            ),
                                            mark.id,
                                        );
                                    }
                                }
                            }
                            MarkData::Label(label) => {
                                if let Some(style) = &label.style {
                                    let position = match &label.position {
                                        LabelPosition::Align(_) => {
                                            LabelRenderPosition::Static(Point::new(0.0, 0.0))
                                        }
                                        LabelPosition::Static(point) => {
                                            LabelRenderPosition::Static(*point)
                                        }
                                        LabelPosition::Follow(path) => {
                                            LabelRenderPosition::Follow(path.clone())
                                        }
                                    };

                                    label_layer.add_node(
                                        create_render_node_label(&label.text, &position, style),
                                        mark.id,
                                    );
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
    }

    pub fn render(&self) {
        for node in &self.rasters {
            self.backend.render(node);
        }

        for layer in self.render_data.layers() {
            for (_, node) in layer.nodes() {
                self.backend.render(node);
            }
        }
    }

    fn clear_data(&mut self) {
        self.rasters.clear();
        self.render_data = RenderData::default();
    }

    fn create_render_node_label_with_symbol(
        &mut self,
        label: &Label,
        symbol: &Symbol,
        mark: &MarkData,
        symbol_collection: &SymbolCollection,
    ) -> RenderNode {
        let style = label.style.as_ref().unwrap_or(&symbol.label_style);
        let offset = label
            .config
            .as_ref()
            .and_then(|config| config.offset)
            .unwrap_or_default();

        let position = match &label.position {
            LabelPosition::Align(align) => {
                let mut mark = mark.clone();
                match mark {
                    MarkData::Block { ref mut label, .. } => *label = None,
                    MarkData::Line { ref mut label, .. } => *label = None,
                    MarkData::Point { ref mut label, .. } => *label = None,
                    MarkData::Label(_) => unreachable!(),
                }
                // TODO: cache
                let mark_bounding_box = self.get_mark_bounding_box(&mark, None, symbol_collection);

                let label = MarkData::Label(label.clone());
                let label_bounding_box =
                    self.get_mark_bounding_box(&label, None, symbol_collection);

                let compensate = label_bounding_box.min().y;

                match align {
                    LabelAlign::Left => {
                        let topleft = Point::new(
                            mark_bounding_box.min().x - label_bounding_box.width() - offset.x(),
                            mark_bounding_box.center().y - label_bounding_box.max().y * 0.5
                                + offset.y()
                                - compensate,
                        );

                        LabelRenderPosition::Static(topleft)
                    }
                    LabelAlign::Top => {
                        let topleft = Point::new(
                            mark_bounding_box.center().x - label_bounding_box.width() * 0.5
                                + offset.x(),
                            mark_bounding_box.min().y - label_bounding_box.max().y - offset.y(),
                        );

                        LabelRenderPosition::Static(topleft)
                    }
                    LabelAlign::Right => {
                        let topleft = Point::new(
                            mark_bounding_box.max().x + offset.x(),
                            mark_bounding_box.center().y - label_bounding_box.max().y * 0.5
                                + offset.y()
                                - compensate,
                        );

                        LabelRenderPosition::Static(topleft)
                    }
                    LabelAlign::Bottom => {
                        let topleft = Point::new(
                            mark_bounding_box.center().x - label_bounding_box.width() * 0.5
                                + offset.x(),
                            mark_bounding_box.max().y + offset.y() - compensate,
                        );

                        LabelRenderPosition::Static(topleft)
                    }
                }
            }
            LabelPosition::Static(p) => {
                LabelRenderPosition::Static(Point::new(p.x() + offset.x(), p.y() + offset.y()))
            }
            LabelPosition::Follow(path) => LabelRenderPosition::Follow(path.clone()),
        };

        create_render_node_label(&label.text, &position, &style)
    }

    fn get_mark_bounding_box(
        &mut self,
        mark: &MarkData,
        id: Option<MarkId>,
        symbol_collection: &SymbolCollection,
    ) -> Rect {
        if let Some(rect) = id.and_then(|id| self.bbox_cache.get(&id)) {
            return *rect;
        }

        let mut nodes = vec![];

        match mark {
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

                            nodes.push(create_render_node_point(geo, element));
                        }
                    }

                    if let Some(label) = label {
                        nodes.push(self.create_render_node_label_with_symbol(
                            label,
                            symbol,
                            mark,
                            symbol_collection,
                        ));
                    }
                }
            }
            MarkData::Line {
                geo, symbol, label, ..
            } => {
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

                            let (mut stroke_nodes, mut fill_nodes) =
                                create_render_node_line(&geo, element);
                            nodes.append(&mut stroke_nodes);
                            nodes.append(&mut fill_nodes);
                        }
                    }

                    if let Some(label) = label {
                        nodes.push(self.create_render_node_label_with_symbol(
                            label,
                            symbol,
                            mark,
                            symbol_collection,
                        ));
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

                            nodes.append(&mut create_render_node_block(geo, element));
                        }
                    }

                    if let Some(label) = label {
                        nodes.push(self.create_render_node_label_with_symbol(
                            label,
                            symbol,
                            mark,
                            symbol_collection,
                        ));
                    }
                }
            }
            MarkData::Label(label) => {
                if let Some(style) = &label.style {
                    let position = match &label.position {
                        LabelPosition::Align(_) => {
                            LabelRenderPosition::Static(Point::new(0.0, 0.0))
                        }
                        LabelPosition::Static(point) => LabelRenderPosition::Static(*point),
                        LabelPosition::Follow(path) => LabelRenderPosition::Follow(path.clone()),
                    };

                    nodes.push(create_render_node_label(&label.text, &position, style));
                }
            }
        }

        let rect = self.backend.bounding_box(nodes);

        if let Some(id) = id {
            self.bbox_cache.put(id, rect);
        }

        rect
    }
}
