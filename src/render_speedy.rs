use std::collections::HashMap;

use speedy2d::color::Color;
use speedy2d::dimen::{UVec2, Vec2};
use speedy2d::shape::Polygon;
use speedy2d::window::{
    KeyScancode, MouseScrollDistance, UserEventSender, VirtualKeyCode, WindowCreationOptions,
    WindowHandler, WindowHelper, WindowPosition, WindowSize,
};
use speedy2d::{Graphics2D, Window};

use crate::osm_db;
use crate::types::chunk::Coord;

pub fn render_map() -> Result<(), Box<dyn std::error::Error>> {
    let window = Window::new_with_user_events(
        "NFS minimap",
        WindowCreationOptions::new_windowed(
            WindowSize::PhysicalPixels(UVec2::new(800, 800)),
            Some(WindowPosition::Center),
        ),
    )?;

    let user_event_sender = window.create_user_event_sender();

    window.run_loop(MyWindowHandler {
        map: HashMap::new(),
        current_lat: 46.767864,
        current_lon: 23.563522,
        from_lat: 46.75,
        from_lon: 23.58,
        to_lat: 46.80,
        to_lon: 23.63,
        zoom_level: 5.0,
        rotation_angle: 0.0,
        translation_x: 0.0,
        translation_y: 0.0,
        user_event_sender,
    });
}

struct MyWindowHandler {
    map: HashMap<String, HashMap<i64, Vec<Coord>>>,
    current_lat: f64,
    current_lon: f64,
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
    zoom_level: f32,
    rotation_angle: f32,
    translation_x: f32,
    translation_y: f32,
    user_event_sender: UserEventSender<()>,
}

impl MyWindowHandler {
    fn coords_to_screen_pos(&self, lat: f64, lon: f64, img_size: UVec2) -> Vec2 {
        let world_pos = self.coords_to_world_pos(lat, lon, img_size);
        let transformed_pos = self.apply_transformations(world_pos, img_size);
        transformed_pos
    }

    fn coords_to_world_pos(&self, lat: f64, lon: f64, img_size: UVec2) -> Vec2 {
        let x = ((lon - self.from_lon) / (self.to_lon - self.from_lon) * img_size.x as f64) as f32;
        let y = ((self.to_lat - lat) / (self.to_lat - self.from_lat) * img_size.y as f64) as f32;

        Vec2::new(x, y)
    }

    fn apply_transformations(&self, pos: Vec2, img_size: UVec2) -> Vec2 {
        let cos_angle = self.rotation_angle.cos();
        let sin_angle = self.rotation_angle.sin();

        let translated_pos = Vec2::new(
            pos.x - (img_size.x as f32) / 2.0,
            pos.y - (img_size.y as f32) / 2.0,
        ) * self.zoom_level;

        Vec2::new(
            translated_pos.x * cos_angle - translated_pos.y * sin_angle,
            translated_pos.x * sin_angle + translated_pos.y * cos_angle,
        ) + Vec2::new(
            ((img_size.x as f32) / 2.0) + self.translation_x,
            ((img_size.y as f32) / 2.0) + self.translation_y,
        )
    }

    fn draw_ways(
        &self,
        helper: &mut WindowHelper,
        graphics: &mut Graphics2D,
        ways: &HashMap<i64, Vec<Coord>>,
        thickness: f32,
        color: Color,
    ) {
        let img_size = helper.get_size_pixels();

        ways.iter().for_each(|(_way_id, coords)| {
            let mut sorted_coords = coords.clone();
            sorted_coords.sort_by(|a, b| a.2.cmp(&b.2));
            for window in sorted_coords.windows(2) {
                let start = window[0];
                let end = window[1];

                let start_pos = self.coords_to_screen_pos(start.0, start.1, img_size);
                let end_pos = self.coords_to_screen_pos(end.0, end.1, img_size);

                graphics.draw_line(start_pos, end_pos, thickness, color);
            }
        });
    }

    fn draw_buildings(
        &self,
        helper: &mut WindowHelper,
        graphics: &mut Graphics2D,
        buildings: &HashMap<i64, Vec<Coord>>,
        color: Color,
    ) {
        let img_size = helper.get_size_pixels();

        buildings.iter().for_each(|(_building_id, coords)| {
            let mut sorted_coords = coords.clone();
            sorted_coords.sort_by(|a, b| a.2.cmp(&b.2));
            let mut points: Vec<Vec2> = Vec::new();
            for coord in sorted_coords.iter() {
                let pos = self.coords_to_screen_pos(coord.0, coord.1, img_size);
                points.push(pos);
            }
            if points.len() >= 3 {
                let polygon = Polygon::new(&points);
                graphics.draw_polygon(&polygon, Vec2::new(0.0, 0.0), color);
            }
        });
    }
}

impl WindowHandler for MyWindowHandler {
    fn on_start(
        &mut self,
        helper: &mut WindowHelper<()>,
        _info: speedy2d::window::WindowStartupInfo,
    ) {
        println!(
            "Loading map data from {},{} to {},{}...",
            self.from_lat, self.from_lon, self.to_lat, self.to_lon
        );
        match osm_db::read_data(self.from_lat, self.from_lon, self.to_lat, self.to_lon) {
            Ok(map) => {
                println!("Map data loaded successfully.");
                self.map = map;
                helper.request_redraw();
            }
            Err(e) => {
                // Handle the error, e.g., log or terminate
                eprintln!("Failed to read map data: {:?}", e);
                // Optionally terminate the window loop
                helper.terminate_loop();
            }
        }
    }

    fn on_user_event(&mut self, _helper: &mut WindowHelper<()>, _user_event: ()) {
        // Handle user events here
    }

    fn on_key_down(
        &mut self,
        helper: &mut WindowHelper<()>,
        virtual_key_code: Option<VirtualKeyCode>,
        _scancode: KeyScancode,
    ) {
        if let Some(key) = virtual_key_code {
            if key == VirtualKeyCode::Escape {
                helper.terminate_loop();
            } else if key == VirtualKeyCode::Left {
                self.rotation_angle -= 0.1;
                helper.request_redraw();
            } else if key == VirtualKeyCode::Right {
                self.rotation_angle += 0.1;
                helper.request_redraw();
            } else if key == VirtualKeyCode::W {
                self.translation_y += 10.0;
                helper.request_redraw();
            } else if key == VirtualKeyCode::S {
                self.translation_y -= 10.0;
                helper.request_redraw();
            } else if key == VirtualKeyCode::A {
                self.translation_x += 10.0;
                helper.request_redraw();
            } else if key == VirtualKeyCode::D {
                self.translation_x -= 10.0;
                helper.request_redraw();
            }
        }
    }

    fn on_mouse_wheel_scroll(
        &mut self,
        helper: &mut WindowHelper<()>,
        distance: MouseScrollDistance,
    ) {
        match distance {
            MouseScrollDistance::Lines { y, .. } => {
                self.zoom_level += (y * 0.1) as f32;
                helper.request_redraw();
            }
            MouseScrollDistance::Pixels { y, .. } => {
                self.zoom_level += (y * 0.01) as f32;
                helper.request_redraw();
            }
            _ => { /* Ignore other types of scroll distances */ }
        }
    }

    fn on_draw(&mut self, helper: &mut WindowHelper, graphics: &mut Graphics2D) {
        graphics.clear_screen(Color::BLACK);

        // draw order is important
        // draw from smaller roads to bigger roads
        if let Some(ways) = self.map.get("railway") {
            self.draw_ways(
                helper,
                graphics,
                ways,
                2.0,
                Color::from_hex_argb(0xBBFCB274),
            );
        }

        if let Some(ways) = self.map.get("tertiary_road") {
            self.draw_ways(helper, graphics, ways, 4.0, Color::GRAY);
        }

        if let Some(ways) = self.map.get("secondary_road") {
            self.draw_ways(helper, graphics, ways, 6.0, Color::LIGHT_GRAY);
        }

        if let Some(buildings) = self.map.get("building") {
            self.draw_buildings(helper, graphics, buildings, Color::DARK_GRAY);
        }

        if let Some(fuel_stations) = self.map.get("fuel") {
            self.draw_buildings(
                helper,
                graphics,
                fuel_stations,
                Color::from_hex_rgb(0x9667E0),
            );
        }

        if let Some(restaurants) = self.map.get("restaurant") {
            self.draw_buildings(helper, graphics, restaurants, Color::from_hex_rgb(0xF9DC5C));
        }

        if let Some(naturals) = self.map.get("natural") {
            self.draw_buildings(helper, graphics, naturals, Color::from_hex_argb(0xCCA8D38D));
        }

        if let Some(ways) = self.map.get("main_road") {
            self.draw_ways(helper, graphics, ways, 10.0, Color::WHITE);
        }

        if let Some(ways) = self.map.get("waterway") {
            self.draw_ways(
                helper,
                graphics,
                ways,
                6.0,
                Color::from_hex_argb(0xCC8DBEE1),
            );
        }

        helper.request_redraw();
    }
}
