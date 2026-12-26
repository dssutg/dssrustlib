use crate::*;

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Point {
    /// `x` component.
    pub x: c_int,
    /// `y` component.
    pub y: c_int,
}

///
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FPoint {
    /// `x` component.
    pub x: f32,
    /// `y` component.
    pub y: f32,
}

/// SDL struct `Rect`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Field `x`.
    pub x: c_int,
    /// Field `x`.
    pub y: c_int,
    /// Field `w`.
    pub w: c_int,
    /// Field `w`.
    pub h: c_int,
}

/// SDL struct `FRect`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FRect {
    /// Field `x`.
    pub x: f32,
    /// Field `x`.
    pub y: f32,
    /// Field `w`.
    pub w: f32,
    /// Field `w`.
    pub h: f32,
}

/// Converts an integer rectangle into a floating-point rectangle.
/// # Safety `frect` must point to valid writable memory.
pub unsafe fn RectToFRect(rect: Rect, frect: *mut FRect) {
    (*frect).x = rect.x as f32;
    (*frect).y = rect.y as f32;
    (*frect).w = rect.w as f32;
    (*frect).h = rect.h as f32;
    return;
}
/// Returns true when `p` lies inside `r` (integer half-open bounds).
pub fn PointInRect(p: Point, r: Rect) -> bool {
    return p.x >= r.x && p.x < (r.x + r.w) && p.y >= r.y && p.y < (r.y + r.h);
}
/// Returns true when `p` lies inside `r` (inclusive floating bounds).
pub fn PointInRectFloat(p: FPoint, r: FRect) -> bool {
    return p.x >= r.x && p.x <= (r.x + r.w) && p.y >= r.y && p.y <= (r.y + r.h);
}
/// Returns true when `r` has no positive area.
pub fn RectEmpty(r: Rect) -> bool {
    return r.w <= 0 || r.h <= 0;
}
/// Returns true when two integer rectangles are equal.
pub fn RectEqual(a: Rect, b: Rect) -> bool {
    return a == b;
}
/// Compares floating-point rectangles component-wise with `epsilon`.
pub fn RectsEqualEpsilon(a: FRect, b: FRect, epsilon: f32) -> bool {
    return (a.x - b.x).abs() <= epsilon
        && (a.y - b.y).abs() <= epsilon
        && (a.w - b.w).abs() <= epsilon
        && (a.h - b.h).abs() <= epsilon;
}
/// Compares floating-point rectangles with `FLT_EPSILON`.
pub fn RectsEqualFloat(a: FRect, b: FRect) -> bool {
    return RectsEqualEpsilon(a, b, FLT_EPSILON);
}

unsafe extern "C" {
    /// SDL C binding `SDL_HasRectIntersection`.
    #[link_name = "SDL_HasRectIntersection"]
    pub fn HasRectIntersection(A: *mut Rect, B: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetRectIntersection`.
    #[link_name = "SDL_GetRectIntersection"]
    pub fn GetRectIntersection(A: *mut Rect, B: *mut Rect, result: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetRectUnion`.
    #[link_name = "SDL_GetRectUnion"]
    pub fn GetRectUnion(A: *mut Rect, B: *mut Rect, result: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetRectEnclosingPoints`.
    #[link_name = "SDL_GetRectEnclosingPoints"]
    pub fn GetRectEnclosingPoints(
        points: *mut Point,
        count: c_int,
        clip: *mut Rect,
        result: *mut Rect,
    ) -> bool;
    /// SDL C binding `SDL_GetRectAndLineIntersection`.
    #[link_name = "SDL_GetRectAndLineIntersection"]
    pub fn GetRectAndLineIntersection(
        rect: *mut Rect,
        X1: *mut c_int,
        Y1: *mut c_int,
        X2: *mut c_int,
        Y2: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_HasRectIntersectionFloat`.
    #[link_name = "SDL_HasRectIntersectionFloat"]
    pub fn HasRectIntersectionFloat(A: *mut FRect, B: *mut FRect) -> bool;
    /// SDL C binding `SDL_GetRectIntersectionFloat`.
    #[link_name = "SDL_GetRectIntersectionFloat"]
    pub fn GetRectIntersectionFloat(A: *mut FRect, B: *mut FRect, result: *mut FRect) -> bool;
    /// SDL C binding `SDL_GetRectUnionFloat`.
    #[link_name = "SDL_GetRectUnionFloat"]
    pub fn GetRectUnionFloat(A: *mut FRect, B: *mut FRect, result: *mut FRect) -> bool;
    /// SDL C binding `SDL_GetRectEnclosingPointsFloat`.
    #[link_name = "SDL_GetRectEnclosingPointsFloat"]
    pub fn GetRectEnclosingPointsFloat(
        points: *mut FPoint,
        count: c_int,
        clip: *mut FRect,
        result: *mut FRect,
    ) -> bool;
    /// SDL C binding `SDL_GetRectAndLineIntersectionFloat`.
    #[link_name = "SDL_GetRectAndLineIntersectionFloat"]
    pub fn GetRectAndLineIntersectionFloat(
        rect: *mut FRect,
        X1: *mut f32,
        Y1: *mut f32,
        X2: *mut f32,
        Y2: *mut f32,
    ) -> bool;
}
