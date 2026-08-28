use binrw::binrw;
use mapress_core::primitives;

#[binrw]
#[brw(little)]
pub(super) struct Line {
    len: u32,
    #[br(count = len)]
    points: Vec<Point>,
}

impl From<&primitives::Line> for Line {
    fn from(value: &primitives::Line) -> Self {
        // feel free to panic here!
        let len = u32::try_from(value.0.len()).unwrap();

        Line {
            len,
            points: value
                .0
                .iter()
                .map(|coord| Point {
                    x: coord.x,
                    y: coord.y,
                })
                .collect::<Vec<Point>>(),
        }
    }
}

impl Into<primitives::Line> for Line {
    fn into(self) -> primitives::Line {
        primitives::Line::from(
            self.points
                .into_iter()
                .map(|point| point.into())
                .collect::<Vec<primitives::Point>>(),
        )
    }
}

#[binrw]
#[brw(little)]
pub(super) struct Point {
    x: f64,
    y: f64,
}

impl From<primitives::Point> for Point {
    fn from(value: primitives::Point) -> Self {
        Point {
            x: value.x(),
            y: value.y(),
        }
    }
}

impl Into<primitives::Point> for Point {
    fn into(self) -> primitives::Point {
        primitives::Point::new(self.x, self.y)
    }
}

#[binrw]
#[brw(little)]
pub(super) struct Polygon {
    exterior: Line,
    interior_count: u32,
    #[br(count = interior_count)]
    interiors: Vec<Line>,
}

impl From<&primitives::Polygon> for Polygon {
    fn from(value: &primitives::Polygon) -> Self {
        // feel free to panic here!
        let interior_count = u32::try_from(value.num_interior_rings()).unwrap();

        Polygon {
            exterior: Line::from(value.exterior()),
            interior_count,
            interiors: value
                .interiors()
                .iter()
                .map(|interior| Line::from(interior))
                .collect::<Vec<Line>>(),
        }
    }
}

impl Into<primitives::Polygon> for Polygon {
    fn into(self) -> primitives::Polygon {
        primitives::Polygon::new(
            self.exterior.into(),
            self.interiors
                .into_iter()
                .map(|interior| interior.into())
                .collect::<Vec<primitives::Line>>(),
        )
    }
}
