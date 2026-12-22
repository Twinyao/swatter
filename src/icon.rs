use crate::drawing::{Color, Point, WHITE, distance, draw};

const CORNER: f32 = 0.23;
const EYES: [Point; 2] = [(0.29, 0.27), (0.71, 0.27)];
const EYE_REACH: f32 = 0.09;
const EYE_HALF_WIDTH: f32 = 0.0475;
const LETTER_START: Point = (0.94, 0.2);
const LETTER_CURVES: [[Point; 3]; 6] = [
    [(0.84, 0.06), (0.68, 0.0), (0.5, 0.0)],
    [(0.2, 0.0), (0.04, 0.1), (0.04, 0.26)],
    [(0.04, 0.44), (0.26, 0.47), (0.5, 0.5)],
    [(0.74, 0.53), (0.96, 0.57), (0.96, 0.75)],
    [(0.96, 0.9), (0.8, 1.0), (0.5, 1.0)],
    [(0.3, 1.0), (0.14, 0.94), (0.05, 0.8)],
];
const LETTER_RIGHT: f32 = 0.8;
const LETTER_TOP: f32 = 0.53;
const LETTER_LENGTH: f32 = 0.6;
const LETTER_WIDTH: f32 = 0.3;
const LETTER_HALF_WIDTH: f32 = 0.05;
const CURVE_STEPS: u8 = 10;
const TOP: Color = [240.0, 84.0, 72.0];
const BOTTOM: Color = [198.0, 34.0, 52.0];

pub fn render(size: u32) -> Vec<u8> {
    let letter = lying_letter();
    draw(size, |point| {
        if !is_in_square(point) {
            return None;
        }
        if is_on_eye(point) || is_on_letter(point, &letter) {
            return Some(WHITE);
        }
        Some(std::array::from_fn(|channel| {
            TOP[channel] + (BOTTOM[channel] - TOP[channel]) * point.1
        }))
    })
}

fn lying_letter() -> Vec<Point> {
    let mut start = LETTER_START;
    let mut points = vec![start];
    for [first, second, end] in LETTER_CURVES {
        for step in 1..=CURVE_STEPS {
            let share = f32::from(step) / f32::from(CURVE_STEPS);
            points.push(on_curve([start, first, second, end], share));
        }
        start = end;
    }
    points
        .into_iter()
        .map(|(x, y)| {
            (
                LETTER_RIGHT - LETTER_LENGTH * y,
                LETTER_TOP + LETTER_WIDTH * x,
            )
        })
        .collect()
}

fn on_curve(points: [Point; 4], share: f32) -> Point {
    let rest = 1.0 - share;
    let weights = [
        rest.powi(3),
        3.0 * rest.powi(2) * share,
        3.0 * rest * share.powi(2),
        share.powi(3),
    ];
    points
        .iter()
        .zip(weights)
        .fold((0.0, 0.0), |(x, y), (point, weight)| {
            (x + point.0 * weight, y + point.1 * weight)
        })
}

fn is_in_square((x, y): Point) -> bool {
    let beyond = |value: f32| ((value - 0.5).abs() - (0.5 - CORNER)).max(0.0);
    beyond(x).hypot(beyond(y)) <= CORNER
}

fn is_on_eye(point: Point) -> bool {
    EYES.iter().any(|(x, y)| {
        let across = ((point.0 - x).abs(), (point.1 - y).abs());
        distance(across, (0.0, 0.0), (EYE_REACH, EYE_REACH)) <= EYE_HALF_WIDTH
    })
}

fn is_on_letter(point: Point, letter: &[Point]) -> bool {
    letter
        .windows(2)
        .any(|ends| distance(point, ends[0], ends[1]) <= LETTER_HALF_WIDTH)
}
