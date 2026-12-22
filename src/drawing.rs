const SAMPLES: u32 = 4;

pub const WHITE: Color = [255.0; 3];

pub type Point = (f32, f32);
pub type Color = [f32; 3];

pub fn draw(size: u32, color_at: impl Fn(Point) -> Option<Color>) -> Vec<u8> {
    let mut pixels = Vec::new();
    for y in 0..size {
        for x in 0..size {
            pixels.extend(pixel(x, y, size, &color_at));
        }
    }
    pixels
}

pub fn distance(point: Point, start: Point, end: Point) -> f32 {
    let along = (end.0 - start.0, end.1 - start.1);
    let from_start = (point.0 - start.0, point.1 - start.1);
    let length_squared = along.0 * along.0 + along.1 * along.1;
    let share = (from_start.0 * along.0 + from_start.1 * along.1) / length_squared;
    let share = share.clamp(0.0, 1.0);
    (from_start.0 - along.0 * share).hypot(from_start.1 - along.1 * share)
}

fn pixel(x: u32, y: u32, size: u32, color_at: impl Fn(Point) -> Option<Color>) -> [u8; 4] {
    let step = 1.0 / (size * SAMPLES) as f32;
    let mut inside = 0.0;
    let mut total = [0.0_f32; 3];
    for sample in 0..SAMPLES * SAMPLES {
        let point = (
            ((x * SAMPLES + sample % SAMPLES) as f32 + 0.5) * step,
            ((y * SAMPLES + sample / SAMPLES) as f32 + 0.5) * step,
        );
        let Some(color) = color_at(point) else {
            continue;
        };
        inside += 1.0;
        for channel in 0..3 {
            total[channel] += color[channel];
        }
    }
    if inside == 0.0 {
        return [0; 4];
    }
    let alpha = inside / (SAMPLES * SAMPLES) as f32 * 255.0;
    let [red, green, blue] = total.map(|sum| (sum / inside).round() as u8);
    [red, green, blue, alpha.round() as u8]
}
