use crate::primitives::Point;

const POINT_RADIUS: i32 = 3;

#[derive(Copy, Clone)]
pub struct Color(pub u32);
pub const BLUE: Color = Color(0x0000FFFF);
pub const GREEN: Color = Color(0x0000FF00);
pub const RED: Color = Color(0x00FF0000);
pub const WHITE: Color = Color(0x00FFFFFF);
pub const YELLOW: Color = Color(0x00FFFF00);
pub const BLACK: Color = Color(0x00000000);

pub struct Painter<'a> {
    buffer: &'a mut [u32],
    width: usize,
    height: usize,
}

impl<'a> Painter<'a> {
    pub fn new(buffer: &'a mut [u32], width: usize, height: usize) -> Self {
        Self { buffer, width, height }
    }

    pub fn clear(&mut self, color: Color) {
        self.buffer.iter_mut().for_each(|p| *p = color.0);
    }

    fn plot(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            self.buffer[y as usize * self.width + x as usize] = color.0;
        }
    }

    pub fn draw_point(&mut self, p: Point, color: Color) {
        let (cx, cy) = (p.x as i32, p.y as i32);
        for dy in -POINT_RADIUS..=POINT_RADIUS {
            for dx in -POINT_RADIUS..=POINT_RADIUS {
                if dx * dx + dy * dy <= POINT_RADIUS * POINT_RADIUS {
                    self.plot(cx + dx, cy + dy, color);
                }
            }
        }
    }

    // Bresenham's line algorithm
    pub fn draw_line(&mut self, p1: Point, p2: Point, color: Color) {
        let (mut x0, mut y0) = (p1.x as i32, p1.y as i32);
        let (x1, y1) = (p2.x as i32, p2.y as i32);

        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.plot(x0, y0, color);
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}