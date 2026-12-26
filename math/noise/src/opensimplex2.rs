//!

use crate::internal::*;

/// A 2D coordinate vector `(x, y)`.
pub type Vec2 = [f64; 2];
/// A 3D coordinate vector `(x, y, z)`.
pub type Vec3 = [f64; 3];
/// A 4D coordinate vector `(x, y, z, w)`.
pub type Vec4 = [f64; 4];

/// 2D Simplex noise with the standard lattice orientation.
pub fn noise_2d(seed: i64, coord: Vec2) -> f32 {
    let skew: f64 = SKEW_2D * (coord[0] + coord[1]);
    let skewed: Vec2 = [coord[0] + skew, coord[1] + skew];
    return internal_noise_2d_unskewed_base(seed, skewed);
}

/// 2D Simplex noise with Y pointing down the main diagonal.
/// Useful for 2D sandbox games where Y is vertical; the skew transform and rotation are folded into one coordinate transform.
pub fn noise_2d_improve_x(seed: i64, coord: Vec2) -> f32 {
    let xx: f64 = coord[0] * ROOT_2_OVER_2;
    let yy: f64 = coord[1] * (ROOT_2_OVER_2 * (1.0 + 2.0 * SKEW_2D));
    return internal_noise_2d_unskewed_base(seed, [yy + xx, yy - xx]);
}

/// 3D OpenSimplex2 noise with better visual isotropy in `(X, Y)`.
/// Recommended for 3D terrain and time-varied animations where Z is the "different" coordinate.
pub fn noise_3d_improve_xy(seed: i64, coord: Vec3) -> f32 {
    // Orthonormal rotation, not a skew transform: reorients the cubic lattices so Z points along the main lattice diagonal.
    let xy: f64 = coord[0] + coord[1];
    let s2: f64 = xy * ROTATE_3D_ORTHOGONALIZER;
    let zz: f64 = coord[2] * ROOT_3_OVER_3;
    let r: Vec3 = [
        coord[0] + s2 + zz,
        coord[1] + s2 + zz,
        xy * -ROOT_3_OVER_3 + zz,
    ];
    return internal_noise_3d_unrotated_base(seed, r);
}

/// 3D OpenSimplex2 noise with better visual isotropy in `(X, Z)`.
/// The Y coordinate should be the "different" coordinate for the use case.
pub fn noise_3d_improve_xz(seed: i64, coord: Vec3) -> f32 {
    let xz: f64 = coord[0] + coord[2];
    let s2: f64 = xz * ROTATE_3D_ORTHOGONALIZER;
    let yy: f64 = coord[1] * ROOT_3_OVER_3;
    let r: Vec3 = [
        coord[0] + s2 + yy,
        xz * -ROOT_3_OVER_3 + yy,
        coord[2] + s2 + yy,
    ];
    return internal_noise_3d_unrotated_base(seed, r);
}

/// 3D OpenSimplex2 noise with the fallback rotation option.
/// Prefer [`noise_3d_improve_xy`] or [`noise_3d_improve_xz`]; this variant has more diagonal bias and exists as a fallback.
pub fn noise_3d_fallback(seed: i64, coord: Vec3) -> f32 {
    let bias: f64 = FALLBACK_ROTATE_3D * (coord[0] + coord[1] + coord[2]);
    let biased: Vec3 = [bias - coord[0], bias - coord[1], bias - coord[2]];
    return internal_noise_3d_unrotated_base(seed, biased);
}

/// 4D OpenSimplex2 noise with XYZ oriented like [`noise_3d_improve_xy`].
/// W adds an extra degree of freedom and repeats eventually; recommended for time-varied animations texturing a 3D object where Z is vertical.
pub fn noise_4d_improve_xyz_improve_xy(seed: i64, coord: Vec4) -> f32 {
    let xy: f64 = coord[0] + coord[1];
    let s2: f64 = xy * -0.21132486540518699998;
    let zz: f64 = coord[2] * 0.28867513459481294226;
    let ww: f64 = coord[3] * 0.2236067977499788;

    let xr: f64 = coord[0] + (zz + ww + s2);
    let yr: f64 = coord[1] + (zz + ww + s2);
    let zr: f64 = xy * -0.57735026918962599998 + (zz + ww);
    let wr: f64 = coord[2] * -0.866025403784439 + ww;

    return internal_noise_4d_unskewed_base(seed, [xr, yr, zr, wr]);
}

/// 4D OpenSimplex2 noise with XYZ oriented like [`noise_3d_improve_xz`].
/// W adds an extra degree of freedom and repeats eventually; recommended for time-varied animations texturing a 3D object where Y is vertical.
pub fn noise_4d_improve_xyz_improve_xz(seed: i64, coord: Vec4) -> f32 {
    let xz: f64 = coord[0] + coord[2];
    let s2: f64 = xz * -0.21132486540518699998;
    let yy: f64 = coord[1] * 0.28867513459481294226;
    let ww: f64 = coord[3] * 0.2236067977499788;

    let xr: f64 = coord[0] + (yy + ww + s2);
    let zr: f64 = coord[2] + (yy + ww + s2);
    let yr: f64 = xz * -0.57735026918962599998 + (yy + ww);
    let wr: f64 = coord[1] * -0.866025403784439 + ww;

    return internal_noise_4d_unskewed_base(seed, [xr, yr, zr, wr]);
}

/// 4D OpenSimplex2 noise with XYZ oriented like [`noise_3d_fallback`].
/// Recommended when there is no clear horizontal/vertical distinction.
pub fn noise_4d_improve_xyz(seed: i64, coord: Vec4) -> f32 {
    let xyz: f64 = coord[0] + coord[1] + coord[2];
    let ww: f64 = coord[3] * 0.2236067977499788;
    let s2: f64 = xyz * -0.16666666666666666 + ww;

    let skewed: Vec4 = [coord[0] + s2, coord[1] + s2, coord[2] + s2, -0.5 * xyz + ww];
    return internal_noise_4d_unskewed_base(seed, skewed);
}

/// 4D OpenSimplex2 noise improving both the XY and ZW planes.
pub fn noise_4d_improve_xy_improve_zw(seed: i64, coord: Vec4) -> f32 {
    let s2: f64 = (coord[0] + coord[1]) * -0.178275657951399372
        + (coord[2] + coord[3]) * 0.215623393288842828;
    let t2: f64 = (coord[2] + coord[3]) * -0.403949762580207112
        + (coord[0] + coord[1]) * -0.375199083010075342;

    return internal_noise_4d_unskewed_base(
        seed,
        [coord[0] + s2, coord[1] + s2, coord[2] + t2, coord[3] + t2],
    );
}

/// 4D OpenSimplex2 noise with the fallback lattice orientation.
pub fn noise_4d_fallback(seed: i64, coord: Vec4) -> f32 {
    let skew: f64 = SKEW_4D as f64 * (coord[0] + coord[1] + coord[2] + coord[3]);
    return internal_noise_4d_unskewed_base(
        seed,
        [
            coord[0] + skew,
            coord[1] + skew,
            coord[2] + skew,
            coord[3] + skew,
        ],
    );
}
