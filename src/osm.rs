use std::collections::HashMap;

use osmpbf::{Element, ElementReader};

use crate::types::cached_data::{CachedData, Coord, WayNodeIds};

pub fn read_osm_data(
    filename: &str,
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
) -> Result<CachedData, Box<dyn std::error::Error>> {
    let nodes_reader = ElementReader::from_path(filename)?;

    // First pass: collect all nodes
    let nodes = nodes_reader.par_map_reduce(
        |element| match element {
            Element::Node(ref node)
                if node.lat() >= from_lat
                    && node.lat() <= to_lat
                    && node.lon() >= from_lon
                    && node.lon() <= to_lon =>
            {
                HashMap::from([(node.id(), (node.lat(), node.lon()))])
            }
            Element::DenseNode(ref node)
                if node.lat() >= from_lat
                    && node.lat() <= to_lat
                    && node.lon() >= from_lon
                    && node.lon() <= to_lon =>
            {
                HashMap::from([(node.id(), (node.lat(), node.lon()))])
            }
            _ => HashMap::new(),
        },
        || HashMap::new(),
        |mut acc, x| {
            acc.extend(x);
            acc
        },
    )?;

    // Second pass: collect all ways using the nodes
    let ways_reader = ElementReader::from_path(filename)?;
    let way_types = [
        "motorway",
        "main_road",
        "secondary_road",
        "tertiary_road",
        "waterway",
        "railway",
        "building",
        "natural",
        "aeroway",
    ];

    let ways_map: HashMap<&str, Vec<WayNodeIds>> = ways_reader.par_map_reduce(
        |element| {
            let mut local_map: HashMap<&str, Vec<WayNodeIds>> =
                way_types.iter().map(|&k| (k, Vec::new())).collect();

            if let Element::Way(way) = element {
                let way_nodes = extract_way_nodes(&way, &nodes);
                if way_nodes.is_empty() {
                    return local_map;
                }
                for (k, v) in way.tags() {
                    if k == "highway" {
                        if v == "motorway"
                            || v == "trunk"
                            || v == "motorway_link"
                            || v == "trunk_link"
                        {
                            local_map.get_mut("motorway").unwrap().push(way_nodes);
                        } else if v == "primary" || v == "primary_link" {
                            local_map.get_mut("main_road").unwrap().push(way_nodes);
                        } else if v == "secondary" || v == "secondary_link" {
                            local_map.get_mut("secondary_road").unwrap().push(way_nodes);
                        } else if v == "tertiary"
                            || v == "unclassified"
                            || v == "residential"
                            || v == "tertiary_link"
                        {
                            local_map.get_mut("tertiary_road").unwrap().push(way_nodes);
                        }
                        break;
                    }
                    if way_types.contains(&k) {
                        local_map.get_mut(k).unwrap().push(way_nodes);
                        break;
                    }
                }
            }
            local_map
        },
        || way_types.iter().map(|&k| (k, Vec::new())).collect(),
        |mut acc, x| {
            for &k in &way_types {
                acc.get_mut(k).unwrap().extend(x.get(k).unwrap().clone());
            }
            acc
        },
    )?;

    let motorways = ways_map.get("motorway").cloned().unwrap_or_default();
    let main_roads = ways_map.get("main_road").cloned().unwrap_or_default();
    let secondary_roads = ways_map.get("secondary_road").cloned().unwrap_or_default();
    let tertiary_roads = ways_map.get("tertiary_road").cloned().unwrap_or_default();
    let waterways = ways_map.get("waterway").cloned().unwrap_or_default();
    let railways = ways_map.get("railway").cloned().unwrap_or_default();
    let buildings = ways_map.get("building").cloned().unwrap_or_default();
    let naturals = ways_map.get("natural").cloned().unwrap_or_default();
    let aeroways = ways_map.get("aeroway").cloned().unwrap_or_default();

    Ok(CachedData {
        nodes,
        motorways,
        main_roads,
        secondary_roads,
        tertiary_roads,
        waterways,
        railways,
        buildings,
        naturals,
        aeroways,
    })
}

fn extract_way_nodes(way: &osmpbf::Way, nodes: &HashMap<i64, Coord>) -> WayNodeIds {
    let mut way_nodes = Vec::new();
    for node_ref in way.refs() {
        if nodes.contains_key(&node_ref) {
            way_nodes.push(node_ref);
        }
    }
    way_nodes
}
