use super::font;
use crate::{DebugDraw, Vector3};
use std::fmt::{Arguments, Write};

pub(super) struct Panel<'a> {
    pub draw: &'a mut DebugDraw,
    pub text: &'a mut String,
    pub origin: [u32; 2],
    pub extent: [u32; 2],
    pub scale: u32,
}
impl Panel<'_> {
    fn point(&self, x: f32, y: f32) -> Vector3 {
        let pixel = |axis: usize, v: f32| {
            ((self.origin[axis] as f32 + v * self.scale as f32) * 2.) / self.extent[axis] as f32
                - 1.
        };
        Vector3::new(pixel(0, x), -pixel(1, y), 0.)
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], color: Vector3) {
        self.draw
            .line(self.point(a[0], a[1]), self.point(b[0], b[1]), color);
    }
    pub fn rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: Vector3) {
        for row in 0..h * self.scale {
            let y = y as f32 + (row as f32 + 0.5) / self.scale as f32;
            self.line([x as f32, y], [(x + w) as f32, y], color);
        }
    }
    pub fn label(&mut self, x: u32, y: u32, color: Vector3, args: Arguments<'_>) {
        let mut text = std::mem::take(self.text);
        text.clear();
        text.write_fmt(args).unwrap();
        for (i, c) in text.chars().take(30).enumerate() {
            for (j, bits) in font::rows(c).into_iter().enumerate() {
                let mut col = 0;
                while col < 5 {
                    if bits & (16 >> col) == 0 {
                        col += 1;
                        continue;
                    }
                    let start = col;
                    while col < 5 && bits & (16 >> col) != 0 {
                        col += 1;
                    }
                    self.rect(
                        x + i as u32 * 6 + start,
                        y + j as u32,
                        col - start,
                        1,
                        color,
                    );
                }
            }
        }
        *self.text = text;
    }
}
