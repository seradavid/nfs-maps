pub struct Chunk {
    pub motorways: Vec<WayNodes>,
    pub main_roads: Vec<WayNodes>,
    pub secondary_roads: Vec<WayNodes>,
    pub tertiary_roads: Vec<WayNodes>,
    pub waterways: Vec<WayNodes>,
    pub railways: Vec<WayNodes>,
    pub buildings: Vec<WayNodes>,
    pub naturals: Vec<WayNodes>,
    pub aeroways: Vec<WayNodes>,
    // pub multipolygons: Vec<Vec<WayCoords>>,
}

pub type Coord = (f64, f64, i32); // (latitude, longitude, order in way)
pub type WayNodes = Vec<Coord>;
