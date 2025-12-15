use std::collections::HashMap;

use crate::types::chunk::Coord;

const SELECT_WAYS_INTERSECTING_BOUNDING_BOX: &str = "
SELECT way_nodes.way_id, nodes.lat, nodes.lon, way_nodes.node_order, way_tags.key, way_tags.value
FROM way_nodes
JOIN way_tags ON way_nodes.way_id = way_tags.way_id
JOIN nodes ON way_nodes.node_id = nodes.node_id
JOIN rtree_way ON way_nodes.way_id = rtree_way.way_id
WHERE rtree_way.max_lon >= ? AND rtree_way.min_lon <= ?
 AND  rtree_way.max_lat >= ? AND rtree_way.min_lat <= ?
ORDER BY way_nodes.way_id, way_nodes.node_order;
";

pub fn read_data(
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
) -> Result<HashMap<String, HashMap<i64, Vec<Coord>>>, Box<dyn std::error::Error>> {
    // Implementation for reading data from the database
    let connection = sqlite::Connection::open_thread_safe_with_flags(
        "resources/db/osm_ro.sqlite",
        sqlite::OpenFlags::new().with_read_only(),
    )?;

    let mut statement = connection.prepare(SELECT_WAYS_INTERSECTING_BOUNDING_BOX)?;
    statement.bind((1, from_lon))?;
    statement.bind((2, to_lon))?;
    statement.bind((3, from_lat))?;
    statement.bind((4, to_lat))?;

    let way_types = [
        "motorway",
        "main_road",
        "secondary_road",
        "tertiary_road",
        "waterway",
        "railway",
        "building",
        "fuel",
        "restaurant",
        "natural",
        "aeroway",
    ];
    let mut ways_map: HashMap<String, HashMap<i64, Vec<Coord>>> = HashMap::new();

    statement
        .into_iter()
        .map(|row_result| row_result.unwrap())
        .for_each(|row| {
            let way_id: i64 = row.read::<i64, _>("way_id");
            let lat: f64 = row.read::<f64, _>("lat");
            let lon: f64 = row.read::<f64, _>("lon");
            let node_order: i32 = row.read::<i64, _>("node_order") as i32;
            let k: &str = row.read::<&str, _>("key");
            let v: &str = row.read::<&str, _>("value");
            if k == "highway" {
                if v == "motorway" || v == "trunk" || v == "motorway_link" || v == "trunk_link" {
                    ways_map
                        .entry("motorway".to_string())
                        .or_insert(HashMap::new())
                        .entry(way_id)
                        .or_insert(Vec::new())
                        .push((lat, lon, node_order))
                } else if v == "primary" || v == "primary_link" {
                    ways_map
                        .entry("main_road".to_string())
                        .or_insert(HashMap::new())
                        .entry(way_id)
                        .or_insert(Vec::new())
                        .push((lat, lon, node_order));
                } else if v == "secondary" || v == "secondary_link" {
                    ways_map
                        .entry("secondary_road".to_string())
                        .or_insert(HashMap::new())
                        .entry(way_id)
                        .or_insert(Vec::new())
                        .push((lat, lon, node_order));
                } else if v == "tertiary"
                    || v == "unclassified"
                    || v == "residential"
                    || v == "tertiary_link"
                {
                    ways_map
                        .entry("tertiary_road".to_string())
                        .or_insert(HashMap::new())
                        .entry(way_id)
                        .or_insert(Vec::new())
                        .push((lat, lon, node_order));
                }
            } else if k == "amenity" {
                if v == "fuel" {
                    //TODO: fuel stations should be removed from buildings
                    ways_map
                        .entry("fuel".to_string())
                        .or_insert(HashMap::new())
                        .entry(way_id)
                        .or_insert(Vec::new())
                        .push((lat, lon, node_order));
                } else if v == "restaurant" || v == "fast_food" {
                    ways_map
                        .entry("restaurant".to_string())
                        .or_insert(HashMap::new())
                        .entry(way_id)
                        .or_insert(Vec::new())
                        .push((lat, lon, node_order));
                }
            } else if way_types.contains(&k) {
                ways_map
                    .entry(k.to_string())
                    .or_insert(HashMap::new())
                    .entry(way_id)
                    .or_insert(Vec::new())
                    .push((lat, lon, node_order));
            }
        });

    Ok(ways_map)
}
