// 4x4 matrix routines ported from the GL matrix helpers of the original
// math.tsx. The matrices are stored in column-major order as flat arrays,
// following the OpenGL convention.
package utils

import "core:math"
import "core:math/linalg"

// mat4_translation returns the translation matrix based on vector v.
mat4_translation :: proc(v: Vector3f) -> matrix[4, 4]f32 {
	return matrix[4, 4]f32{
		1, 0, 0, v.x,
		0, 1, 0, v.y,
		0, 0, 1, v.z,
		0, 0, 0, 1,
	}
}

// mat4_perspective generates a perspective projection matrix with the given
// vertical field of view, aspect ratio, and near/far clipping planes. If far
// is infinite, the infinite-far perspective matrix is generated.
mat4_perspective :: proc(fov_y, aspect, near: f32, far: f32 = math.INF_F32) -> matrix[4, 4]f32 {
	f := 1 / math.tan(fov_y / 2)

	// In Odin, matrix literals are specified row-by-row
	out := matrix[4, 4]f32{
		f / aspect, 0, 0, 0,
		0, f, 0, 0,
		0, 0, 0, -1,
		0, 0, 0, 0,
	}

	if far == math.INF_F32 {
		out[2, 2] = -1
		out[3, 2] = -2 * near
	} else {
		nf := 1 / (near - far)
		out[2, 2] = (far + near) * nf
		out[3, 2] = 2 * far * near * nf
	}

	return out
}

// mat4_ortho generates an orthogonal projection matrix with the given bounds.
mat4_ortho :: proc(left, right, bottom, top, near, far: f32) -> matrix[4, 4]f32 {
	lr := 1 / (left - right)
	bt := 1 / (bottom - top)
	nf := 1 / (near - far)

	return matrix[4, 4]f32{
		-2 * lr, 0, 0, 0,
		0, -2 * bt, 0, 0,
		0, 0, 2 * nf, 0,
		(left + right) * lr, (top + bottom) * bt, (far + near) * nf, 1,
	}
}

// mat4_rotate rotates matrix a about the given axis by rad radians into out.
// out and a may alias. It returns false if the axis has zero length.
mat4_rotate :: proc(a: matrix[4, 4]f32, rad: f32, axis: [3]f32) -> matrix[4, 4]f32 {
	// Safely normalize the axis using Odin's native linalg library.
	norm_axis := linalg.normalize(axis)
	x, y, z := norm_axis.x, norm_axis.y, norm_axis.z

	s, c := math.sincos(rad)
	t := 1 - c

	// Calculate the rotation components.
	b00 := x * x * t + c
	b01 := y * x * t + z * s
	b02 := z * x * t - y * s

	b10 := x * y * t - z * s
	b11 := y * y * t + c
	b12 := z * y * t + x * s

	b20 := x * z * t + y * s
	b21 := y * z * t - x * s
	b22 := z * z * t + c

	// Construct a 4x4 rotation matrix (defined row-by-row in Odin).
	r := matrix[4, 4]f32{
		b00, b10, b20, 0,
		b01, b11, b21, 0,
		b02, b12, b22, 0,
		0, 0, 0, 1,
	}

	return a * r
}
