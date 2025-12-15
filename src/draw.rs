use std::collections::HashMap;

use image::{Pixel, Rgba, RgbaImage};
use imageproc::drawing::draw_polygon_mut;
use imageproc::point::Point;

use crate::types::cached_data::{CachedData, Coord, WayNodeIds};

pub fn draw_map(cached_data: &CachedData, from_lat: f64, from_lon: f64, to_lat: f64, to_lon: f64) {
    let mut img = image::RgbaImage::new(3840 * 2, 2160 * 2);

    draw_ways(
        &mut img,
        &cached_data.nodes,
        &cached_data.motorways,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([240, 240, 240, 255]),
        8,
    );

    draw_ways(
        &mut img,
        &cached_data.nodes,
        &cached_data.main_roads,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([210, 210, 210, 255]),
        6,
    );

    draw_ways(
        &mut img,
        &cached_data.nodes,
        &cached_data.secondary_roads,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([190, 190, 190, 180]),
        4,
    );

    draw_ways(
        &mut img,
        &cached_data.nodes,
        &cached_data.tertiary_roads,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([190, 190, 190, 180]),
        2,
    );

    draw_ways(
        &mut img,
        &cached_data.nodes,
        &cached_data.waterways,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([50, 190, 255, 255]),
        6,
    );

    draw_buildings(
        &mut img,
        &cached_data.nodes,
        &cached_data.buildings,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([140, 100, 15, 127]),
    );

    draw_buildings(
        &mut img,
        &cached_data.nodes,
        &cached_data.naturals,
        from_lat,
        from_lon,
        to_lat,
        to_lon,
        Rgba([35, 140, 15, 127]),
    );

    img.save("output_map.png").unwrap();
}

fn lat_lon_to_pixel(
    lat: f64,
    lon: f64,
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
    img_width: u32,
    img_height: u32,
) -> (i32, i32) {
    let lon_range = to_lon - from_lon;
    let lat_range = to_lat - from_lat;

    let x = ((lon - from_lon) / lon_range * img_width as f64) as i32;
    let y = ((lat - from_lat) / lat_range * img_height as f64) as i32;

    (x, y)
}

fn draw_ways(
    img: &mut image::RgbaImage,
    nodes: &HashMap<i64, Coord>,
    ways: &Vec<WayNodeIds>,
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
    color: Rgba<u8>,
    thickness: i32,
) {
    for way in ways {
        for window in way.windows(2) {
            let (lat0, lon0) = nodes.get(&window[0]).cloned().unwrap_or_default();
            let (lat1, lon1) = nodes.get(&window[1]).cloned().unwrap_or_default();

            if lat0 < from_lat
                || lat0 > to_lat
                || lon0 < from_lon
                || lon1 > to_lon
                || lat1 < from_lat
                || lat1 > to_lat
                || lon1 < from_lon
                || lon1 > to_lon
            {
                continue;
            }

            let (x0, y0) = lat_lon_to_pixel(
                lat0,
                lon0,
                from_lat,
                from_lon,
                to_lat,
                to_lon,
                img.width(),
                img.height(),
            );
            let (x1, y1) = lat_lon_to_pixel(
                lat1,
                lon1,
                from_lat,
                from_lon,
                to_lat,
                to_lon,
                img.width(),
                img.height(),
            );

            if thickness <= 1 {
                draw_line_wu(img, x0, y0, x1, y1, color);
                continue;
            }

            for offset in -thickness / 2..=thickness / 2 {
                let (offset_x, offset_y) = perpendicular_offset(x0, y0, x1, y1, offset);
                let x0 = x0 + offset_x;
                let y0 = y0 + offset_y;
                let x1 = x1 + offset_x;
                let y1 = y1 + offset_y;
                draw_line_wu(img, x0, y0, x1, y1, color);
            }
        }
    }
}

fn perpendicular_offset(x0: i32, y0: i32, x1: i32, y1: i32, offset: i32) -> (i32, i32) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    if dx == 0 && dy == 0 {
        return (0, 0); // No offset needed for zero-length line
    }
    let length = ((dx * dx + dy * dy) as f64).sqrt();
    let offset_x = (-dy as f64 * offset as f64 / length).round() as i32;
    let offset_y = (dx as f64 * offset as f64 / length).round() as i32;
    (offset_x, offset_y)
}

fn draw_line_wu(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba<u8>) {
    let (dx, dy) = (((x1 - x0).abs() as u32), ((y1 - y0).abs() as u32));
    let (mut x0, mut y0, mut x1, mut y1) = if dy > dx {
        (y0, x0, y1, x1)
    } else {
        (x0, y0, x1, y1)
    };

    if x0 > x1 {
        std::mem::swap(&mut x0, &mut x1);
        std::mem::swap(&mut y0, &mut y1);
    }

    let gradient = if x1 - x0 == 0 {
        1.0
    } else {
        (y1 - y0) as f32 / (x1 - x0) as f32
    };
    let mut intery = (y0 as f32) + gradient * 0.5;

    for x in x0..=x1 {
        if dy > dx {
            plot(
                img,
                intery.floor() as i32,
                x,
                color,
                1.0 - (intery - intery.floor()),
            );
            plot(
                img,
                intery.floor() as i32 + 1,
                x,
                color,
                intery - intery.floor(),
            );
        } else {
            plot(
                img,
                x,
                intery.floor() as i32,
                color,
                1.0 - (intery - intery.floor()),
            );
            plot(
                img,
                x,
                intery.floor() as i32 + 1,
                color,
                intery - intery.floor(),
            );
        }
        intery += gradient;
    }
}

fn plot(img: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>, alpha: f32) {
    if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
        let pixel = img.get_pixel_mut(x as u32, y as u32);
        *pixel = interpolate(*pixel, color, alpha);
    }
}

fn interpolate(c1: Rgba<u8>, c2: Rgba<u8>, t: f32) -> Rgba<u8> {
    c1.map2(&c2, |a, b| {
        let a = a as f32;
        let b = b as f32;
        (a * (1.0 - t) + b * t) as u8
    })
}

fn draw_buildings(
    img: &mut RgbaImage,
    nodes: &HashMap<i64, Coord>,
    buildings: &Vec<WayNodeIds>,
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
    color: Rgba<u8>,
) {
    for building in buildings {
        let mut pixels = Vec::new();

        for point in building {
            let (lat, lon) = nodes.get(point).cloned().unwrap_or_default();

            let (x, y) = lat_lon_to_pixel(
                lat,
                lon,
                from_lat,
                from_lon,
                to_lat,
                to_lon,
                img.width(),
                img.height(),
            );

            let new_point = Point::new(x, y);
            if !pixels.contains(&new_point) {
                pixels.push(new_point);
            }
        }

        if let Some(first) = pixels.first() {
            if let Some(last) = pixels.last() {
                if first == last {
                    pixels.pop();
                }
            }
        }

        draw_polygon_mut(img, &pixels, color);
    }
}
