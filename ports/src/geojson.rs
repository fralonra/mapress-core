use geojson::{Feature, GeoJson, GeometryValue};
use mapress_core::{
    mark::{Mark, MarkData},
    primitives::Point,
};

use crate::errors::Error;

const ERR_STR_INVALID_GEOMETRY: &'static str = "Invalid geojson feature. No geometry.";

pub fn load_from_str(str: &str) -> Result<Vec<MarkData>, Error> {
    let gj: GeoJson = match str.parse() {
        Ok(gj) => gj,
        Err(err) => {
            return Err(Error::Parse(err.to_string()));
        }
    };

    load_from_gj(gj)
}

pub fn load_from_gj(gj: GeoJson) -> Result<Vec<MarkData>, Error> {
    match gj {
        GeoJson::Geometry(geometry) => todo!(),
        GeoJson::Feature(feature) => todo!(),
        GeoJson::FeatureCollection(feature_collection) => todo!(),
    }

    Ok(())
}

fn feature_to_mark(feature: &Feature) -> Result<MarkData, Error> {
    let Some(geometry) = &feature.geometry else {
        return Err(Error::Parse(ERR_STR_INVALID_GEOMETRY.to_owned()));
    };

    let geo = match &geometry.value {
        GeometryValue::Point { coordinates } => {
            MarkData::new_point(Point::new(coordinates[0], coordinates[1]))
        }
        GeometryValue::MultiPoint { coordinates } => todo!(),
        GeometryValue::LineString { coordinates } => todo!(),
        GeometryValue::MultiLineString { coordinates } => todo!(),
        GeometryValue::Polygon { coordinates } => todo!(),
        GeometryValue::MultiPolygon { coordinates } => todo!(),
        GeometryValue::GeometryCollection { geometries } => todo!(),
    };
}

fn mark_to_feature(mark: &MarkData) -> Result<Feature, Error> {}
