use std::f32::consts::FRAC_PI_4;

use crate::drawing::{Color, Point, WHITE, distance, draw};

pub const SIZE: i32 = 32;
pub const HOTSPOT: i32 = 12;

const GRID: f32 = 48.0;
const GRID_HOTSPOT: f32 = GRID * HOTSPOT as f32 / SIZE as f32;

const RED: Color = [216.0, 50.0, 63.0];
const DARK: Color = [19.0, 19.0, 22.0];
const WING: Color = [185.0, 211.0, 230.0];

const NET_HALF_SIZE: Point = (11.5, 13.5);
const NET_CORNER: f32 = 5.0;
const NET_FRAME: f32 = 1.5;
const NET_OUTLINE: f32 = 2.5;
const NET_COLUMNS: [f32; 3] = [-5.0, 0.0, 5.0];
const NET_ROWS: [f32; 4] = [-7.2, -2.4, 2.4, 7.2];
const NET_THREAD: f32 = 0.8;

const STICK: [Point; 2] = [(0.0, 13.0), (0.0, 36.0)];
const GRIP: [Point; 2] = [(0.0, 27.0), (0.0, 36.0)];
const STICK_HALF_WIDTH: f32 = 1.8;
const STICK_OUTLINE: f32 = 3.5;
const GRIP_HALF_WIDTH: f32 = 2.8;
const GRIP_OUTLINE: f32 = 4.5;

const FLY_TURN: f32 = 0.35;
const FLY_SCALE: f32 = 1.15;
const FLY_EYE: Point = (1.4, -5.0);
const FLY_EYE_RADIUS: f32 = 1.1;
const FLY_HEAD: Point = (0.0, -4.2);
const FLY_HEAD_RADIUS: f32 = 2.4;
const FLY_BODY: Point = (0.0, 1.2);
const FLY_BODY_RADII: Point = (2.7, 4.4);
const FLY_WING: Point = (3.3, 2.2);
const FLY_WING_RADII: Point = (2.0, 4.4);
const FLY_WING_TURN: f32 = 0.42;
const FLY_WING_EDGE: f32 = 0.35;
const FLY_LEGS: [[Point; 2]; 3] = [
    [(2.0, -1.0), (5.4, -3.4)],
    [(2.0, 1.0), (6.0, 1.0)],
    [(1.5, 3.4), (4.0, 7.4)],
];
const FLY_LEG_HALF_WIDTH: f32 = 0.5;
const FLY_OUTLINE: f32 = 1.2;

pub fn render(size: u32) -> Vec<u8> {
    draw(size, |(x, y)| {
        let from_hotspot = (x * GRID - GRID_HOTSPOT, y * GRID - GRID_HOTSPOT);
        let on_fly = turned(from_hotspot, FLY_TURN);
        let on_swatter = turned(from_hotspot, FRAC_PI_4);
        fly_color((on_fly.0 / FLY_SCALE, on_fly.1 / FLY_SCALE))
            .or_else(|| net_color(on_swatter))
            .or_else(|| handle_color(on_swatter))
    })
}

fn fly_color(point: Point) -> Option<Color> {
    let point = (point.0.abs(), point.1);
    if between(point, FLY_EYE) <= FLY_EYE_RADIUS {
        return Some(RED);
    }
    let from_wing = turned((point.0 - FLY_WING.0, point.1 - FLY_WING.1), FLY_WING_TURN);
    if is_in_ellipse(from_wing, FLY_WING_RADII, -FLY_WING_EDGE) {
        return Some(WING);
    }
    let from_body = (point.0 - FLY_BODY.0, point.1 - FLY_BODY.1);
    let to_legs = FLY_LEGS
        .iter()
        .map(|[start, end]| distance(point, *start, *end))
        .fold(f32::INFINITY, f32::min);
    let is_fly = |margin: f32| {
        is_in_ellipse(from_wing, FLY_WING_RADII, FLY_WING_EDGE + margin)
            || is_in_ellipse(from_body, FLY_BODY_RADII, margin)
            || between(point, FLY_HEAD) <= FLY_HEAD_RADIUS + margin
            || to_legs <= FLY_LEG_HALF_WIDTH + margin
    };
    if is_fly(0.0) {
        return Some(DARK);
    }
    is_fly(FLY_OUTLINE).then_some(WHITE)
}

fn net_color((x, y): Point) -> Option<Color> {
    let beyond = (
        x.abs() - NET_HALF_SIZE.0 + NET_CORNER,
        y.abs() - NET_HALF_SIZE.1 + NET_CORNER,
    );
    let to_edge =
        beyond.0.max(0.0).hypot(beyond.1.max(0.0)) + beyond.0.max(beyond.1).min(0.0) - NET_CORNER;
    if to_edge > NET_OUTLINE {
        return None;
    }
    let is_near =
        |lines: &[f32], place: f32| lines.iter().any(|line| (place - line).abs() <= NET_THREAD);
    let is_thread = to_edge < 0.0 && (is_near(&NET_COLUMNS, x) || is_near(&NET_ROWS, y));
    if is_thread || to_edge.abs() <= NET_FRAME {
        return Some(RED);
    }
    Some(WHITE)
}

fn handle_color(point: Point) -> Option<Color> {
    let to_grip = distance(point, GRIP[0], GRIP[1]);
    let to_stick = distance(point, STICK[0], STICK[1]);
    if to_grip <= GRIP_HALF_WIDTH {
        return Some(DARK);
    }
    if to_grip <= GRIP_OUTLINE {
        return Some(WHITE);
    }
    if to_stick <= STICK_HALF_WIDTH {
        return Some(DARK);
    }
    (to_stick <= STICK_OUTLINE).then_some(WHITE)
}

fn turned((x, y): Point, angle: f32) -> Point {
    let (sin, cos) = angle.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

fn between(first: Point, second: Point) -> f32 {
    (first.0 - second.0).hypot(first.1 - second.1)
}

fn is_in_ellipse((x, y): Point, (width, height): Point, margin: f32) -> bool {
    (x / (width + margin)).hypot(y / (height + margin)) <= 1.0
}
