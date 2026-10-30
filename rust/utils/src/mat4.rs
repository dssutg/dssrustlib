// 4x4 matrix routines ported from the GL matrix helpers of the original
// math.tsx. The matrices are stored in column-major order as flat arrays,
// following the OpenGL convention.
//
// Port adaptation: Odin's matrix[4, 4]f32 literals are specified row-by-row,
// while indexing m[row, col]; the port keeps the same row-by-row literal shape
// as [[f32; 4]; 4] (row-major logical arrays) so literals and index sites read
// identically to the Odin source. Matrix multiplication is the standard
// out[c][r] = sum(a[c][k] * r[k][r]) product (Odin's `a * r` operator).

use crate::vector::Vector3f;

// Matrix4 is Odin's matrix[4, 4]f32: indexed [row][col], literals row-by-row,
// OpenGL column-major storage semantics.
pub type Matrix4 = [[f32; 4]; 4];

// mat4_translation returns the translation matrix based on vector v.
pub fn mat4_translation(v: Vector3f) -> Matrix4 {
    let mut m: Matrix4 = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    m[0][3] = v.x;
    m[1][3] = v.y;
    m[2][3] = v.z;
    m
}

// mat4_perspective generates a perspective projection matrix with the given
// vertical field of view, aspect ratio, and near/far clipping planes. If far
// is infinite, the infinite-far perspective matrix is generated.
// (Odin's far parameter defaults to math.INF_F32; Rust callers pass
// f32::INFINITY explicitly.)
pub fn mat4_perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Matrix4 {
    let f = 1.0 / (fov_y / 2.0).tan();

    // In Odin, matrix literals are specified row-by-row
    let mut out: Matrix4 = [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, 0.0, -1.0],
        [0.0, 0.0, 0.0, 0.0],
    ];

    if far == f32::INFINITY {
        out[2][2] = -1.0;
        out[3][2] = -2.0 * near;
    } else {
        let nf = 1.0 / (near - far);
        out[2][2] = (far + near) * nf;
        out[3][2] = 2.0 * far * near * nf;
    }

    out
}

// mat4_ortho generates an orthogonal projection matrix with the given bounds.
pub fn mat4_ortho(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Matrix4 {
    let lr = 1.0 / (left - right);
    let bt = 1.0 / (bottom - top);
    let nf = 1.0 / (near - far);

    [
        [-2.0 * lr, 0.0, 0.0, 0.0],
        [0.0, -2.0 * bt, 0.0, 0.0],
        [0.0, 0.0, 2.0 * nf, 0.0],
        [
            (left + right) * lr,
            (top + bottom) * bt,
            (far + near) * nf,
            1.0,
        ],
    ]
}

// mat4_rotate rotates matrix a about the given axis by rad radians into out.
// out and a may alias. It returns false if the axis has zero length.
pub fn mat4_rotate(a: Matrix4, rad: f32, axis: [f32; 3]) -> Matrix4 {
    // Safely normalize the axis using Odin's native linalg library.
    // core:math/linalg normalize: v / length(v).
    let (ax, ay, az) = (axis[0], axis[1], axis[2]);
    let l = (ax * ax + ay * ay + az * az).sqrt();
    let (x, y, z) = (ax / l, ay / l, az / l);

    // Odin core:math sincos(rad) -> (s, c).
    let s = rad.sin();
    let c = rad.cos();
    let t = 1.0 - c;

    // Calculate the rotation components.
    let b00 = x * x * t + c;
    let b01 = y * x * t + z * s;
    let b02 = z * x * t - y * s;

    let b10 = x * y * t - z * s;
    let b11 = y * y * t + c;
    let b12 = z * y * t + x * s;

    let b20 = x * z * t + y * s;
    let b21 = y * z * t - x * s;
    let b22 = z * z * t + c;

    // Construct a 4x4 rotation matrix (defined row-by-row in Odin).
    let r: Matrix4 = [
        [b00, b10, b20, 0.0],
        [b01, b11, b21, 0.0],
        [b02, b12, b22, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    matrix_mul(a, r)
}

// matrix_mul is Odin's `a * r` matrix product for matrix[4, 4]f32.
fn matrix_mul(a: Matrix4, r: Matrix4) -> Matrix4 {
    let mut out: Matrix4 = [[0.0; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            let mut sum = 0.0f32;
            for k in 0..4 {
                sum += a[row][k] * r[k][col];
            }
            out[row][col] = sum;
        }
    }
    out
}
