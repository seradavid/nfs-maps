use bincode::{Decode, Encode};
use std::collections::HashMap;

#[derive(Encode, Decode)]
pub struct CachedData {
    pub nodes: HashMap<i64, Coord>,
    pub motorways: Vec<WayNodeIds>,
    pub main_roads: Vec<WayNodeIds>,
    pub secondary_roads: Vec<WayNodeIds>,
    pub tertiary_roads: Vec<WayNodeIds>,
    pub waterways: Vec<WayNodeIds>,
    pub railways: Vec<WayNodeIds>,
    pub buildings: Vec<WayNodeIds>,
    pub naturals: Vec<WayNodeIds>,
    pub aeroways: Vec<WayNodeIds>,
    // pub multipolygons: Vec<Vec<WayCoords>>,
    // pub graph: HashMap<Coord, Vec<Edge>>,
}

pub type Coord = (f64, f64);
pub type WayNodeIds = Vec<i64>;
