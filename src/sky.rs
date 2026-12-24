//! Draws the night sky: three curtains of light over a few stars.

const NIGHT: [f32; 3] = [5.0, 8.0, 20.0];
const STAR: [f32; 3] = [120.0, 130.0, 160.0];
/// One pixel in this many holds a star.
const STAR_SPACING: u32 = 1400;

struct Curtain {
    color: [f32; 3],
    /// How far down the window it hangs, from 0 to 1.
    height: f32,
    speed: f32,
    folds: f32,
}

const CURTAINS: [Curtain; 3] = [
    Curtain {
        color: [40.0, 230.0, 170.0],
        height: 0.62,
        speed: 0.35,
        folds: 5.0,
    },
    Curtain {
        color: [80.0, 140.0, 255.0],
        height: 0.48,
        speed: -0.27,
        folds: 7.0,
    },
    Curtain {
        color: [170.0, 90.0, 255.0],
        height: 0.34,
        speed: 0.21,
        folds: 4.0,
    },
];

/// Where a curtain's lower edge is in one column of the window, and how bright
/// it is there.
fn edge(curtain: &Curtain, across: f32, seconds: f32) -> (f32, f32) {
    let drift = seconds * curtain.speed;
    let wave = (across * curtain.folds + drift).sin()
        + 0.5 * (across * curtain.folds * 2.3 - drift * 1.7).sin();
    let shimmer =
        0.65 + 0.35 * (across * 31.0 + drift * 9.0).sin() * (across * 13.0 - drift * 5.0).sin();
    (curtain.height + 0.07 * wave, shimmer)
}

/// How much of a curtain's light is at `below` its lower edge: it stops soon
/// under the edge and fades slowly above it.
fn glow(below: f32) -> f32 {
    let reach = if below > 0.0 { 0.025 } else { 0.16 };
    let distance = below / reach;
    1.0 / (1.0 + distance * distance)
}

fn has_star(column: usize, row: usize) -> bool {
    let mixed = (column as u32).wrapping_mul(0x9E37_79B1) ^ (row as u32).wrapping_mul(0x85EB_CA77);
    (mixed ^ (mixed >> 15))
        .wrapping_mul(0x2C1B_3C6D)
        .is_multiple_of(STAR_SPACING)
}

fn packed(color: [f32; 3]) -> u32 {
    color.iter().fold(0, |pixel, &light| {
        pixel << 8 | light.clamp(0.0, 255.0) as u32
    })
}

/// Fills `pixels`, rows of `width` pixels each written 0x00RRGGBB, with the sky
/// at a moment.
pub fn draw(pixels: &mut [u32], width: usize, seconds: f32) {
    let height = pixels.len() / width;
    let edges: Vec<[(f32, f32); 3]> = (0..width)
        .map(|column| {
            CURTAINS
                .each_ref()
                .map(|curtain| edge(curtain, column as f32 / width as f32, seconds))
        })
        .collect();
    for (row, line) in pixels.chunks_exact_mut(width).enumerate() {
        let down = row as f32 / height as f32;
        for (column, (pixel, edges)) in line.iter_mut().zip(&edges).enumerate() {
            let mut color = if has_star(column, row) { STAR } else { NIGHT };
            for (curtain, (at, brightness)) in CURTAINS.iter().zip(edges) {
                let light = 0.75 * brightness * glow(down - at);
                for (sum, part) in color.iter_mut().zip(curtain.color) {
                    *sum += part * light;
                }
            }
            *pixel = packed(color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_is_packed_and_never_overflows_into_the_next() {
        assert_eq!(packed([1.0, 2.0, 3.0]), 0x0001_0203);
        assert_eq!(packed([999.0, -5.0, 255.0]), 0x00FF_00FF);
    }

    #[test]
    fn the_sky_moves() {
        let (mut now, mut later) = (vec![0; 64 * 36], vec![0; 64 * 36]);
        draw(&mut now, 64, 0.0);
        draw(&mut later, 64, 1.0);
        assert_ne!(now, later);
    }
}
