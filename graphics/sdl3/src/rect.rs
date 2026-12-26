#![allow(missing_docs)]
//! Safe rectangle and point types.

use std::hash::{Hash, Hasher};
use std::ops::{
    Add, AddAssign, BitAnd, BitOr, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Neg, Sub,
    SubAssign,
};

/// The maximal integer value usable for rectangles.
pub fn max_int_value() -> u32 {
    return i32::MAX as u32 / 2;
}

/// The minimal integer value usable for rectangle positions.
pub fn min_int_value() -> i32 {
    return i32::MIN / 2;
}

fn clamp_size(val: u32) -> u32 {
    if val == 0 {
        return 1;
    }
    if val > max_int_value() {
        return max_int_value();
    }
    return val;
}

fn clamp_position(val: i32) -> i32 {
    if val > max_int_value() as i32 {
        return max_int_value() as i32;
    }
    if val < min_int_value() {
        return min_int_value();
    }
    return val;
}

fn clamped_mul(a: i32, b: i32) -> i32 {
    match a.checked_mul(b) {
        Some(val) => return val,
        None => {
            if (a < 0) ^ (b < 0) {
                return min_int_value();
            }
            return max_int_value() as i32;
        }
    }
}

/// A non-empty integer rectangle.
#[derive(Clone, Copy)]
pub struct Rect {
    raw: crate::sdl3_rect::Rect,
}

impl std::fmt::Debug for Rect {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        return write!(
            fmt,
            "Rect {{ x: {}, y: {}, w: {}, h: {} }}",
            self.raw.x, self.raw.y, self.raw.w, self.raw.h
        );
    }
}

impl PartialEq for Rect {
    fn eq(&self, other: &Rect) -> bool {
        return self.raw.x == other.raw.x
            && self.raw.y == other.raw.y
            && self.raw.w == other.raw.w
            && self.raw.h == other.raw.h;
    }
}

impl Eq for Rect {}

impl Hash for Rect {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.x.hash(state);
        self.raw.y.hash(state);
        self.raw.w.hash(state);
        self.raw.h.hash(state);
        return;
    }
}

impl Default for Rect {
    fn default() -> Rect {
        return Rect::new(0, 0, 0, 0);
    }
}

impl Rect {
    /// Creates a rectangle from position and size.
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Rect {
        return Rect {
            raw: crate::sdl3_rect::Rect {
                x: clamp_position(x),
                y: clamp_position(y),
                w: clamp_size(width) as i32,
                h: clamp_size(height) as i32,
            },
        };
    }

    /// Creates a rectangle centered on the given point.
    pub fn from_center<P>(center: P, width: u32, height: u32) -> Rect
    where
        P: Into<Point>,
    {
        let mut rect = Rect {
            raw: crate::sdl3_rect::Rect {
                x: 0,
                y: 0,
                w: clamp_size(width) as i32,
                h: clamp_size(height) as i32,
            },
        };
        rect.center_on(center.into());
        return rect;
    }

    pub fn x(&self) -> i32 {
        return self.raw.x;
    }

    pub fn y(&self) -> i32 {
        return self.raw.y;
    }

    pub fn width(&self) -> u32 {
        return self.raw.w as u32;
    }

    pub fn height(&self) -> u32 {
        return self.raw.h as u32;
    }

    pub fn size(&self) -> (u32, u32) {
        return (self.width(), self.height());
    }

    pub fn set_x(&mut self, x: i32) {
        self.raw.x = clamp_position(x);
        return;
    }

    pub fn set_y(&mut self, y: i32) {
        self.raw.y = clamp_position(y);
        return;
    }

    pub fn set_width(&mut self, width: u32) {
        self.raw.w = clamp_size(width) as i32;
        return;
    }

    pub fn set_height(&mut self, height: u32) {
        self.raw.h = clamp_size(height) as i32;
        return;
    }

    pub fn left(&self) -> i32 {
        return self.raw.x;
    }

    pub fn right(&self) -> i32 {
        return self.raw.x.wrapping_add(self.raw.w);
    }

    pub fn top(&self) -> i32 {
        return self.raw.y;
    }

    pub fn bottom(&self) -> i32 {
        return self.raw.y.wrapping_add(self.raw.h);
    }

    pub fn center(&self) -> Point {
        return Point::new(self.raw.x + self.raw.w / 2, self.raw.y + self.raw.h / 2);
    }

    pub fn top_left(&self) -> Point {
        return Point::new(self.left(), self.top());
    }

    pub fn top_right(&self) -> Point {
        return Point::new(self.right(), self.top());
    }

    pub fn bottom_left(&self) -> Point {
        return Point::new(self.left(), self.bottom());
    }

    pub fn bottom_right(&self) -> Point {
        return Point::new(self.right(), self.bottom());
    }

    pub fn set_right(&mut self, right: i32) {
        self.raw.x = clamp_position(clamp_position(right) - self.raw.w);
        return;
    }

    pub fn set_bottom(&mut self, bottom: i32) {
        self.raw.y = clamp_position(clamp_position(bottom) - self.raw.h);
        return;
    }

    pub fn center_on<P>(&mut self, point: P)
    where
        P: Into<(i32, i32)>,
    {
        let pair = point.into();
        self.raw.x = clamp_position(clamp_position(pair.0) - self.raw.w / 2);
        self.raw.y = clamp_position(clamp_position(pair.1) - self.raw.h / 2);
        return;
    }

    /// Moves this rectangle, clamping coordinates to avoid overflow.
    pub fn offset(&mut self, x: i32, y: i32) {
        match self.raw.x.checked_add(x) {
            Some(value) => self.raw.x = clamp_position(value),
            None => {
                if x >= 0 {
                    self.raw.x = max_int_value() as i32;
                } else {
                    self.raw.x = i32::MIN;
                }
            }
        }
        match self.raw.y.checked_add(y) {
            Some(value) => self.raw.y = clamp_position(value),
            None => {
                if y >= 0 {
                    self.raw.y = max_int_value() as i32;
                } else {
                    self.raw.y = i32::MIN;
                }
            }
        }
        return;
    }

    /// Alias for [`Rect::offset`].
    pub fn offset_in_place(&mut self, x: i32, y: i32) {
        self.offset(x, y);
        return;
    }

    pub fn reposition<P>(&mut self, point: P)
    where
        P: Into<(i32, i32)>,
    {
        let pair = point.into();
        self.raw.x = clamp_position(pair.0);
        self.raw.y = clamp_position(pair.1);
        return;
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.raw.w = clamp_size(width) as i32;
        self.raw.h = clamp_size(height) as i32;
        return;
    }

    pub fn contains_point<P>(&self, point: P) -> bool
    where
        P: Into<(i32, i32)>,
    {
        let pair = point.into();
        let inside_x = pair.0 >= self.left() && pair.0 < self.right();
        return inside_x && pair.1 >= self.top() && pair.1 < self.bottom();
    }

    pub fn contains_rect(&self, other: Rect) -> bool {
        return other.left() >= self.left()
            && other.right() <= self.right()
            && other.top() >= self.top()
            && other.bottom() <= self.bottom();
    }

    /// Alias for [`Rect::contains_rect`].
    pub fn contains(&self, other: Rect) -> bool {
        return self.contains_rect(other);
    }

    pub fn raw(&self) -> *const crate::sdl3_rect::Rect {
        return &self.raw;
    }

    pub fn raw_mut(&mut self) -> *mut crate::sdl3_rect::Rect {
        return &mut self.raw as *mut crate::sdl3_rect::Rect;
    }

    pub fn raw_slice(slice: &[Rect]) -> *const crate::sdl3_rect::Rect {
        return slice.as_ptr() as *const crate::sdl3_rect::Rect;
    }

    pub fn from_ll(raw: crate::sdl3_rect::Rect) -> Rect {
        return Rect { raw };
    }

    pub fn from_raw(raw: crate::sdl3_rect::Rect) -> Rect {
        return Rect { raw };
    }

    /// Calculates the smallest rectangle enclosing a set of points.
    pub fn from_enclose_points<R>(points: &[Point], clipping_rect: R) -> Option<Rect>
    where
        R: Into<Option<Rect>>,
    {
        if points.is_empty() {
            return None;
        }
        let clip = clipping_rect.into();
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;
        let mut found = false;
        let mut index = 0usize;
        while index < points.len() {
            let point = points[index];
            let px = point.x();
            let py = point.y();
            let mut inside = true;
            if let Some(rect) = clip {
                inside = px >= rect.left()
                    && px < rect.right()
                    && py >= rect.top()
                    && py < rect.bottom();
            }
            if inside {
                if px < min_x {
                    min_x = px;
                }
                if py < min_y {
                    min_y = py;
                }
                if px > max_x {
                    max_x = px;
                }
                if py > max_y {
                    max_y = py;
                }
                found = true;
            }
            index += 1;
        }
        if !found {
            return None;
        }
        let w = (max_x as i64 - min_x as i64 + 1).max(1);
        let h = (max_y as i64 - min_y as i64 + 1).max(1);
        if w > u32::MAX as i64 || h > u32::MAX as i64 {
            return None;
        }
        return Some(Rect::new(min_x, min_y, w as u32, h as u32));
    }

    /// Returns true if two rectangles overlap.
    pub fn has_intersection(&self, other: Rect) -> bool {
        let a_right = self.raw.x as i64 + self.raw.w as i64;
        let a_bottom = self.raw.y as i64 + self.raw.h as i64;
        let b_right = other.raw.x as i64 + other.raw.w as i64;
        let b_bottom = other.raw.y as i64 + other.raw.h as i64;
        return (self.raw.x as i64) < b_right
            && (other.raw.x as i64) < a_right
            && (self.raw.y as i64) < b_bottom
            && (other.raw.y as i64) < a_bottom;
    }

    /// Alias for [`Rect::has_intersection`].
    pub fn overlaps(&self, other: Rect) -> bool {
        return self.has_intersection(other);
    }

    /// Calculates the overlap of two rectangles.
    pub fn intersection(&self, other: Rect) -> Option<Rect> {
        let left = self.raw.x.max(other.raw.x);
        let top = self.raw.y.max(other.raw.y);
        let right =
            (self.raw.x as i64 + self.raw.w as i64).min(other.raw.x as i64 + other.raw.w as i64);
        let bottom =
            (self.raw.y as i64 + self.raw.h as i64).min(other.raw.y as i64 + other.raw.h as i64);
        let w = right - left as i64;
        let h = bottom - top as i64;
        if w <= 0 || h <= 0 {
            return None;
        }
        return Some(Rect {
            raw: crate::sdl3_rect::Rect {
                x: left,
                y: top,
                w: w as i32,
                h: h as i32,
            },
        });
    }

    /// Calculates the bounding rectangle of two rectangles.
    pub fn union(&self, other: Rect) -> Rect {
        let left = self.raw.x.min(other.raw.x);
        let top = self.raw.y.min(other.raw.y);
        let right =
            (self.raw.x as i64 + self.raw.w as i64).max(other.raw.x as i64 + other.raw.w as i64);
        let bottom =
            (self.raw.y as i64 + self.raw.h as i64).max(other.raw.y as i64 + other.raw.h as i64);
        return Rect {
            raw: crate::sdl3_rect::Rect {
                x: left,
                y: top,
                w: (right - left as i64) as i32,
                h: (bottom - top as i64) as i32,
            },
        };
    }

    /// Clips a line segment to this rectangle.
    pub fn intersect_line(&self, start: Point, end: Point) -> Option<(Point, Point)> {
        let left = self.left() as f64;
        let right = (self.right() as f64) - 1.0;
        let top = self.top() as f64;
        let bottom = (self.bottom() as f64) - 1.0;
        if right < left || bottom < top {
            return None;
        }
        let x0 = start.x() as f64;
        let y0 = start.y() as f64;
        let x1 = end.x() as f64;
        let y1 = end.y() as f64;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let mut t0 = 0.0f64;
        let mut t1 = 1.0f64;
        let p = [-dx, dx, -dy, dy];
        let q = [x0 - left, right - x0, y0 - top, bottom - y0];
        let mut i = 0usize;
        while i < 4 {
            if p[i] == 0.0 {
                if q[i] < 0.0 {
                    return None;
                }
            } else {
                let r = q[i] / p[i];
                if p[i] < 0.0 {
                    if r > t1 {
                        return None;
                    }
                    if r > t0 {
                        t0 = r;
                    }
                } else {
                    if r < t0 {
                        return None;
                    }
                    if r < t1 {
                        t1 = r;
                    }
                }
            }
            i += 1;
        }
        let sx = (x0 + t0 * dx).round() as i32;
        let sy = (y0 + t0 * dy).round() as i32;
        let ex = (x0 + t1 * dx).round() as i32;
        let ey = (y0 + t1 * dy).round() as i32;
        return Some((Point::new(sx, sy), Point::new(ex, ey)));
    }
}

impl Deref for Rect {
    type Target = crate::sdl3_rect::Rect;
    fn deref(&self) -> &crate::sdl3_rect::Rect {
        return &self.raw;
    }
}

impl DerefMut for Rect {
    fn deref_mut(&mut self) -> &mut crate::sdl3_rect::Rect {
        return &mut self.raw;
    }
}

impl From<Rect> for crate::sdl3_rect::Rect {
    fn from(value: Rect) -> crate::sdl3_rect::Rect {
        return value.raw;
    }
}

impl From<crate::sdl3_rect::Rect> for Rect {
    fn from(raw: crate::sdl3_rect::Rect) -> Rect {
        return Rect { raw };
    }
}

impl From<Rect> for (i32, i32, u32, u32) {
    fn from(value: Rect) -> (i32, i32, u32, u32) {
        return (
            value.raw.x,
            value.raw.y,
            value.raw.w as u32,
            value.raw.h as u32,
        );
    }
}

impl From<(i32, i32, u32, u32)> for Rect {
    fn from(value: (i32, i32, u32, u32)) -> Rect {
        return Rect::new(value.0, value.1, value.2, value.3);
    }
}

impl AsRef<crate::sdl3_rect::Rect> for Rect {
    fn as_ref(&self) -> &crate::sdl3_rect::Rect {
        return &self.raw;
    }
}

impl AsMut<crate::sdl3_rect::Rect> for Rect {
    fn as_mut(&mut self) -> &mut crate::sdl3_rect::Rect {
        return &mut self.raw;
    }
}

impl BitAnd<Rect> for Rect {
    type Output = Option<Rect>;
    fn bitand(self, rhs: Rect) -> Option<Rect> {
        return self.intersection(rhs);
    }
}

impl BitOr<Rect> for Rect {
    type Output = Rect;
    fn bitor(self, rhs: Rect) -> Rect {
        return self.union(rhs);
    }
}

/// An integer point.
#[derive(Copy, Clone)]
pub struct Point {
    raw: crate::sdl3_rect::Point,
}

impl std::fmt::Debug for Point {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        return write!(fmt, "Point {{ x: {}, y: {} }}", self.raw.x, self.raw.y);
    }
}

impl PartialEq for Point {
    fn eq(&self, other: &Point) -> bool {
        return self.raw.x == other.raw.x && self.raw.y == other.raw.y;
    }
}

impl Eq for Point {}

impl Default for Point {
    fn default() -> Point {
        return Point::new(0, 0);
    }
}

impl Hash for Point {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.x.hash(state);
        self.raw.y.hash(state);
        return;
    }
}

impl Deref for Point {
    type Target = crate::sdl3_rect::Point;
    fn deref(&self) -> &crate::sdl3_rect::Point {
        return &self.raw;
    }
}

impl DerefMut for Point {
    fn deref_mut(&mut self) -> &mut crate::sdl3_rect::Point {
        return &mut self.raw;
    }
}

impl AsRef<crate::sdl3_rect::Point> for Point {
    fn as_ref(&self) -> &crate::sdl3_rect::Point {
        return &self.raw;
    }
}

impl AsMut<crate::sdl3_rect::Point> for Point {
    fn as_mut(&mut self) -> &mut crate::sdl3_rect::Point {
        return &mut self.raw;
    }
}

impl From<crate::sdl3_rect::Point> for Point {
    fn from(prim: crate::sdl3_rect::Point) -> Point {
        return Point { raw: prim };
    }
}

impl From<(i32, i32)> for Point {
    fn from(value: (i32, i32)) -> Point {
        return Point::new(value.0, value.1);
    }
}

impl From<Point> for crate::sdl3_rect::Point {
    fn from(value: Point) -> crate::sdl3_rect::Point {
        return value.raw;
    }
}

impl From<Point> for (i32, i32) {
    fn from(value: Point) -> (i32, i32) {
        return (value.x(), value.y());
    }
}

impl Point {
    /// Creates a point from coordinates.
    pub fn new(x: i32, y: i32) -> Point {
        return Point {
            raw: crate::sdl3_rect::Point {
                x: clamp_position(x),
                y: clamp_position(y),
            },
        };
    }

    pub fn from_ll(raw: crate::sdl3_rect::Point) -> Point {
        return Point::new(raw.x, raw.y);
    }

    pub fn raw_slice(slice: &[Point]) -> *const crate::sdl3_rect::Point {
        return slice.as_ptr() as *const crate::sdl3_rect::Point;
    }

    pub fn raw(&self) -> *const crate::sdl3_rect::Point {
        return &self.raw;
    }

    pub fn offset(self, x: i32, y: i32) -> Point {
        let mut nx = self.raw.x;
        let mut ny = self.raw.y;
        match self.raw.x.checked_add(x) {
            Some(value) => nx = value,
            None => {
                if x < 0 {
                    nx = min_int_value();
                } else {
                    nx = max_int_value() as i32;
                }
            }
        }
        match self.raw.y.checked_add(y) {
            Some(value) => ny = value,
            None => {
                if y < 0 {
                    ny = min_int_value();
                } else {
                    ny = max_int_value() as i32;
                }
            }
        }
        return Point::new(nx, ny);
    }

    pub fn scale(self, f: i32) -> Point {
        return Point::new(clamped_mul(self.raw.x, f), clamped_mul(self.raw.y, f));
    }

    pub fn x(self) -> i32 {
        return self.raw.x;
    }

    pub fn y(self) -> i32 {
        return self.raw.y;
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, rhs: Point) -> Point {
        return self.offset(rhs.x(), rhs.y());
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Point) {
        self.raw.x = clamp_position(self.x() + rhs.x());
        self.raw.y = clamp_position(self.y() + rhs.y());
        return;
    }
}

impl Neg for Point {
    type Output = Point;
    fn neg(self) -> Point {
        return Point::new(-self.x(), -self.y());
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, rhs: Point) -> Point {
        return self.offset(-rhs.x(), -rhs.y());
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, rhs: Point) {
        self.raw.x = clamp_position(self.x() - rhs.x());
        self.raw.y = clamp_position(self.y() - rhs.y());
        return;
    }
}

impl Mul<i32> for Point {
    type Output = Point;
    fn mul(self, rhs: i32) -> Point {
        return self.scale(rhs);
    }
}

impl MulAssign<i32> for Point {
    fn mul_assign(&mut self, rhs: i32) {
        self.raw.x = clamped_mul(self.x(), rhs);
        self.raw.y = clamped_mul(self.y(), rhs);
        return;
    }
}

impl Div<i32> for Point {
    type Output = Point;
    fn div(self, rhs: i32) -> Point {
        return Point::new(self.x() / rhs, self.y() / rhs);
    }
}

impl DivAssign<i32> for Point {
    fn div_assign(&mut self, rhs: i32) {
        self.raw.x /= rhs;
        self.raw.y /= rhs;
        return;
    }
}

/// A floating-point point.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct FPoint {
    pub x: f32,
    pub y: f32,
}

impl FPoint {
    pub const fn new(x: f32, y: f32) -> FPoint {
        return FPoint { x, y };
    }

    pub const fn from_ll(raw: crate::sdl3_rect::FPoint) -> FPoint {
        return FPoint { x: raw.x, y: raw.y };
    }

    pub const fn into_raw(self) -> crate::sdl3_rect::FPoint {
        return crate::sdl3_rect::FPoint {
            x: self.x,
            y: self.y,
        };
    }
}

/// A floating-point rectangle.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct FRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl FRect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> FRect {
        return FRect { x, y, w, h };
    }

    pub const fn from_ll(raw: crate::sdl3_rect::FRect) -> FRect {
        return FRect {
            x: raw.x,
            y: raw.y,
            w: raw.w,
            h: raw.h,
        };
    }

    pub const fn into_raw(self) -> crate::sdl3_rect::FRect {
        return crate::sdl3_rect::FRect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        };
    }
}

impl From<Rect> for Option<FRect> {
    fn from(value: Rect) -> Option<FRect> {
        return Some(FRect::new(
            value.raw.x as f32,
            value.raw.y as f32,
            value.raw.w as f32,
            value.raw.h as f32,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_new_clamps_zero_size() {
        let rect = Rect::new(0, 0, 0, 0);
        assert_eq!(rect.size(), (1, 1), "zero size clamps to one");
    }

    #[test]
    fn rect_intersection_and_union() {
        let a = Rect::new(0, 0, 5, 5);
        let b = Rect::new(2, 2, 5, 5);
        assert!(a.has_intersection(b), "rects overlap");
        assert_eq!(
            a.intersection(b),
            Some(Rect::new(2, 2, 3, 3)),
            "intersection bounds"
        );
        assert_eq!(a.union(b), Rect::new(0, 0, 7, 7), "union bounds");
        assert_eq!(
            a & Rect::new(5, 0, 5, 5),
            None,
            "touching edges do not overlap"
        );
    }

    #[test]
    fn rect_contains_and_center() {
        let rect = Rect::new(10, 20, 30, 40);
        assert!(rect.contains_point(Point::new(10, 20)), "top left inside");
        assert!(
            !rect.contains_point(Point::new(40, 20)),
            "right edge outside"
        );
        assert!(rect.contains_rect(Rect::new(20, 30, 5, 5)), "inner rect");
        let centered = Rect::from_center(Point::new(10, 10), 4, 4);
        assert_eq!(centered, Rect::new(8, 8, 4, 4), "centered rect");
    }

    #[test]
    fn rect_line_clip() {
        let rect = Rect::new(1, 1, 5, 5);
        assert_eq!(
            rect.intersect_line(Point::new(0, 0), Point::new(10, 10)),
            Some((Point::new(1, 1), Point::new(5, 5))),
            "diagonal line clip"
        );
    }
}
