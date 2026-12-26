//! Eskil Steenberg's `HxA` 3D asset interchange format.
//! HxA files hold an array of nodes with metadata, optional polygon geometry, or pixel image layer stacks, all stored little-endian without padding.
//! Allocator parameters, allocator-failure plumbing and caller-supplied `file.backing` ownership are replaced by Rust ownership.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![warn(missing_docs)]

use std::vec::Vec;

/// Latest HxA file version written by this package.
pub const LATEST_VERSION: u32 = 3;
/// Human-readable API version string.
pub const VERSION_API: &str = "0.3";
/// Four-byte file magic `"HxA\0"` as a little-endian integer.
pub const MAGIC_NUMBER: u32 = ('H' as u32) | (('x' as u32) << 8) | (('A' as u32) << 16);
/// Maximum metadata nesting accepted by [`read()`] and [`write()`].
pub const MAX_DEPTH: usize = 128;

/// Little-endian 32-bit unsigned integer alias.
pub type u32le = u32;
/// Little-endian 32-bit signed integer alias.
pub type i32le = i32;
/// Little-endian 64-bit signed integer alias.
pub type i64le = i64;
/// Little-endian 32-bit float alias.
pub type f32le = f32;
/// Little-endian 64-bit float alias.
pub type f64le = f64;

/// Node reference index.
pub type Node_Index = u32;

/// Error kinds produced while reading an HxA file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read_Error {
    /// No error.
    None,
    /// Input ended before a required field was read.
    Short_Read,
    /// Input contains an out-of-range tag, magic, magic version or depth.
    Invalid_Data,
    /// The file could not be opened or read.
    Unable_To_Read_File,
    /// Metadata nesting exceeds [`MAX_DEPTH`].
    Max_Depth_Exceeded,
}

/// Error kinds produced while writing an HxA file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write_Error {
    /// No error.
    None,
    /// The output buffer is shorter than [`required_write_size`].
    Buffer_Too_Small,
    /// Writing the output file failed.
    Failed_File_Write,
    /// The in-memory file cannot be represented by HxA.
    Invalid_Data,
}

/// Combined error for file-level read/write entry points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A read error.
    Read(Read_Error),
    /// A write error.
    Write(Write_Error),
}

/// Header fields mirrored on [`File`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Header {
    /// File magic number.
    pub magic_number: u32,
    /// File format version.
    pub version: u32,
    /// Number of nodes stored in the file.
    pub internal_node_count: u32,
}

/// Parsed HxA file.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// File magic number.
    pub magic_number: u32,
    /// File format version.
    pub version: u32,
    /// Number of internal nodes counted by the header.
    pub internal_node_count: u32,
    ///
    pub backing: Vec<u8>,
    /// Decoded nodes.
    pub nodes: Vec<Node>,
}

/// Kind of node stored in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Node_Type {
    /// Node containing only metadata.
    Meta_Only = 0,
    /// Node containing polygon geometry and metadata.
    Geometry = 1,
    /// Node containing image pixel data and metadata.
    Image = 2,
}

/// Element data type of a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Layer_Data_Type {
    /// 8-bit unsigned integer.
    Uint8 = 0,
    /// 32-bit little-endian signed integer.
    Int32 = 1,
    /// 32-bit little-endian IEEE-754 float.
    Float = 2,
    /// 64-bit little-endian IEEE-754 double.
    Double = 3,
}

/// Pixel layout of an image node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image_Type(pub u8);

impl Image_Type {
    /// Six-sided cube in +x, -x, +y, -y, +z, -z order.
    pub const Image_Cube: Image_Type = Image_Type(0);
    /// One-dimensional pixel data.
    pub const Image_1D: Image_Type = Image_Type(1);
    /// Two-dimensional pixel data.
    pub const Image_2D: Image_Type = Image_Type(2);
    /// Three-dimensional pixel data.
    pub const Image_3D: Image_Type = Image_Type(3);
}

/// Type tag of a metadata value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Meta_Value_Type {
    /// Signed 64-bit integer array.
    Int64 = 0,
    /// 64-bit float array.
    Double = 1,
    /// Node reference array.
    Node = 2,
    /// Text bytes.
    Text = 3,
    /// Binary bytes.
    Binary = 4,
    /// Nested metadata array.
    Meta = 5,
}

/// Value payload attached to a [`Meta`] entry.
#[derive(Clone, Debug)]
pub enum Meta_Value {
    /// Signed 64-bit integer array.
    Int64(Vec<i64>),
    /// 64-bit float array.
    Double(Vec<f64>),
    /// Node reference array.
    Node(Vec<Node_Index>),
    /// Text bytes.
    Text(Vec<u8>),
    /// Binary bytes.
    Binary(Vec<u8>),
    /// Nested metadata array.
    Meta(Vec<Meta>),
}

/// Named metadata entry.
#[derive(Clone, Debug, Default)]
pub struct Meta {
    /// Metadata name, at most 255 bytes when written.
    pub name: Vec<u8>,
    /// Typed metadata payload.
    pub value: Meta_Value,
}

impl Default for Meta_Value {
    fn default() -> Meta_Value {
        return Meta_Value::Binary(Vec::new());
    }
}

/// Typed data array of a layer.
#[derive(Clone, Debug)]
pub enum Layer_Data {
    /// 8-bit unsigned bytes.
    Uint8(Vec<u8>),
    /// 32-bit little-endian signed integers.
    Int32(Vec<i32>),
    /// 32-bit little-endian floats.
    Float(Vec<f32>),
    /// 64-bit little-endian floats.
    Double(Vec<f64>),
}

impl Default for Layer_Data {
    fn default() -> Layer_Data {
        return Layer_Data::Uint8(Vec::new());
    }
}

/// Named layer of a primitive stack.
#[derive(Clone, Debug, Default)]
pub struct Layer {
    /// Layer name, at most 255 bytes when written.
    pub name: Vec<u8>,
    /// Components per element (colors/vectors/etc.).
    pub components: u8,
    /// Typed layer values.
    pub data: Layer_Data,
}

/// Array of layers sharing the same element count.
pub type Layer_Stack = Vec<Layer>;

/// Geometry payload of a geometry node.
#[derive(Clone, Debug, Default)]
pub struct Node_Geometry {
    /// Number of vertices.
    pub vertex_count: u32,
    /// Stack of per-vertex layers; layer 0 is conventionally `vertex`.
    pub vertex_stack: Layer_Stack,
    /// Number of edge corners.
    pub edge_corner_count: u32,
    /// Stack of per-corner layers; layer 0 is conventionally `reference`.
    pub corner_stack: Layer_Stack,
    /// Stack of per-edge layers.
    pub edge_stack: Layer_Stack,
    /// Number of polygons.
    pub face_count: u32,
    /// Stack of per-face layers.
    pub face_stack: Layer_Stack,
}

/// Image payload of an image node.
#[derive(Clone, Debug)]
pub struct Node_Image {
    /// Pixel layout tag.
    pub r#type: Image_Type,
    /// Resolution for the dimensions used by the layout.
    pub resolution: [u32le; 3],
    /// Image layer stack.
    pub image_stack: Layer_Stack,
}

impl Default for Node_Image {
    fn default() -> Node_Image {
        return Node_Image {
            r#type: Image_Type::Image_Cube,
            resolution: [1, 1, 1],
            image_stack: Vec::new(),
        };
    }
}

/// Content variant of a node.
#[derive(Clone, Debug, Default)]
pub enum Node_Content {
    /// Node carries metadata only.
    #[default]
    Meta_Only,
    /// Node carries polygon geometry.
    Geometry(Node_Geometry),
    /// Node carries image pixels.
    Image(Node_Image),
}

/// File node with metadata and optional geometry/image content.
#[derive(Clone, Debug, Default)]
pub struct Node {
    /// Node metadata entries.
    pub meta_data: Vec<Meta>,
    /// Node content.
    pub content: Node_Content,
}

/* Hard conventions. */

/// Hard convention: base vertex layer name.
pub const CONVENTION_HARD_BASE_VERTEX_LAYER_NAME: &str = "vertex";
/// Hard convention: base vertex layer id.
pub const CONVENTION_HARD_BASE_VERTEX_LAYER_ID: usize = 0;
/// Hard convention: base vertex layer component count.
pub const CONVENTION_HARD_BASE_VERTEX_LAYER_COMPONENTS: u8 = 3;
/// Hard convention: base corner layer name.
pub const CONVENTION_HARD_BASE_CORNER_LAYER_NAME: &str = "reference";
/// Hard convention: base corner layer id.
pub const CONVENTION_HARD_BASE_CORNER_LAYER_ID: usize = 0;
/// Hard convention: base corner layer component count.
pub const CONVENTION_HARD_BASE_CORNER_LAYER_COMPONENTS: u8 = 1;
/// Hard convention: base corner layer type.
pub const CONVENTION_HARD_BASE_CORNER_LAYER_TYPE: Layer_Data_Type = Layer_Data_Type::Int32;
/// Hard convention: edge neighbour layer name.
pub const CONVENTION_HARD_EDGE_NEIGHBOUR_LAYER_NAME: &str = "neighbour";
/// Hard convention: edge neighbour layer type.
pub const CONVENTION_HARD_EDGE_NEIGHBOUR_LAYER_TYPE: Layer_Data_Type = Layer_Data_Type::Int32;

/* Soft conventions. */

/// Soft convention: sequence layer name.
pub const CONVENTION_SOFT_LAYER_SEQUENCE0: &str = "sequence";
/// Soft convention: UV layer name.
pub const CONVENTION_SOFT_LAYER_NAME_UV0: &str = "uv";
/// Soft convention: normals layer name.
pub const CONVENTION_SOFT_LAYER_NORMALS: &str = "normal";
/// Soft convention: binormal layer name.
pub const CONVENTION_SOFT_LAYER_BINORMAL: &str = "binormal";
/// Soft convention: tangent layer name.
pub const CONVENTION_SOFT_LAYER_TANGENT: &str = "tangent";
/// Soft convention: color layer name.
pub const CONVENTION_SOFT_LAYER_COLOR: &str = "color";
/// Soft convention: creases layer name.
pub const CONVENTION_SOFT_LAYER_CREASES: &str = "creases";
/// Soft convention: selection layer name.
pub const CONVENTION_SOFT_LAYER_SELECTION: &str = "select";
/// Soft convention: skin weight layer name.
pub const CONVENTION_SOFT_LAYER_SKIN_WEIGHT: &str = "skining_weight";
/// Soft convention: skin reference layer name.
pub const CONVENTION_SOFT_LAYER_SKIN_REFERENCE: &str = "skining_reference";
/// Soft convention: blendshape layer name.
pub const CONVENTION_SOFT_LAYER_BLENDSHAPE: &str = "blendshape";
/// Soft convention: additive blendshape layer name.
pub const CONVENTION_SOFT_LAYER_ADD_BLENDSHAPE: &str = "addblendshape";
/// Soft convention: material id layer name.
pub const CONVENTION_SOFT_LAYER_MATERIAL_ID: &str = "material";
/// Soft convention: albedo image layer name.
pub const CONVENTION_SOFT_ALBEDO: &str = "albedo";
/// Soft convention: light image layer name.
pub const CONVENTION_SOFT_LIGHT: &str = "light";
/// Soft convention: displacement image layer name.
pub const CONVENTION_SOFT_DISPLACEMENT: &str = "displacement";
/// Soft convention: distortion image layer name.
pub const CONVENTION_SOFT_DISTORTION: &str = "distortion";
/// Soft convention: ambient occlusion image layer name.
pub const CONVENTION_SOFT_AMBIENT_OCCLUSION: &str = "ambient_occlusion";
/// Soft convention: node name tag.
pub const CONVENTION_SOFT_NAME: &str = "name";
/// Soft convention: node transform tag.
pub const CONVENTION_SOFT_TRANSFORM: &str = "transform";

/// Releases metadata storage.
pub fn meta_destroy(_meta: Meta) {
    return;
}

/// Releases node storage.
pub fn nodes_destroy(_nodes: Vec<Node>) {
    return;
}

/// Releases a file's storage.
pub fn file_destroy(_file: File) {
    return;
}

/// Number of resolution dimensions used by an image layout.
fn image_dimensions(t: Image_Type) -> usize {
    if t == Image_Type::Image_1D {
        return 1;
    }
    if t == Image_Type::Image_2D || t == Image_Type::Image_Cube {
        return 2;
    }
    if t == Image_Type::Image_3D {
        return 3;
    }
    return 0;
}

/// Computes total pixel count, reporting overflow.
fn image_pixel_count(img: &Node_Image) -> (u64, bool) {
    let mut count: u64 = 1;
    if img.r#type == Image_Type::Image_Cube {
        count = 6;
    }
    let dims = image_dimensions(img.r#type);
    let mut d = 0usize;
    while d < dims {
        let next = count.checked_mul(img.resolution[d] as u64);
        match next {
            Some(v) => count = v,
            None => return (0, false),
        }
        d += 1;
    }
    return (count, true);
}

/// Cursor used by the reader.
struct Reader<'a> {
    filename: &'a str,
    data: &'a [u8],
    offset: usize,
    print_error: bool,
}

impl<'a> Reader<'a> {
    fn remaining(&self) -> usize {
        return self.data.len() - self.offset;
    }

    fn fail(&self, err: Read_Error, msg: &str) -> Read_Error {
        if self.print_error {
            eprintln!("HxA Error: file '{}' {}", self.filename, msg);
        }
        return err;
    }

    fn read_u8(&mut self) -> Result<u8, Read_Error> {
        if self.remaining() < 1 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!("failed to read value at offset {}", self.offset).as_str(),
            ));
        }
        let v = self.data[self.offset];
        self.offset += 1;
        return Ok(v);
    }

    fn read_u32(&mut self) -> Result<u32, Read_Error> {
        if self.remaining() < 4 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!("failed to read value at offset {}", self.offset).as_str(),
            ));
        }
        let mut b = [0u8; 4];
        let mut i = 0usize;
        while i < 4 {
            b[i] = self.data[self.offset + i];
            i += 1;
        }
        self.offset += 4;
        return Ok(u32::from_le_bytes(b));
    }

    fn read_bytes(&mut self, count: usize) -> Result<Vec<u8>, Read_Error> {
        if count > self.remaining() {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "failed to read array of {} elements at offset {}",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        let out = self.data[self.offset..self.offset + count].to_vec();
        self.offset += count;
        return Ok(out);
    }

    fn read_i64_array(&mut self, count: u64) -> Result<Vec<i64>, Read_Error> {
        if count > (self.remaining() / 8) as u64 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "failed to read array of {} elements at offset {}",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        let mut out: Vec<i64> = Vec::with_capacity(count as usize);
        let mut k = 0u64;
        while k < count {
            let mut b = [0u8; 8];
            let mut i = 0usize;
            while i < 8 {
                b[i] = self.data[self.offset + i];
                i += 1;
            }
            self.offset += 8;
            out.push(i64::from_le_bytes(b));
            k += 1;
        }
        return Ok(out);
    }

    fn read_f64_array(&mut self, count: u64) -> Result<Vec<f64>, Read_Error> {
        if count > (self.remaining() / 8) as u64 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "failed to read array of {} elements at offset {}",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        let mut out: Vec<f64> = Vec::with_capacity(count as usize);
        let mut k = 0u64;
        while k < count {
            let mut b = [0u8; 8];
            let mut i = 0usize;
            while i < 8 {
                b[i] = self.data[self.offset + i];
                i += 1;
            }
            self.offset += 8;
            out.push(f64::from_bits(u64::from_le_bytes(b)));
            k += 1;
        }
        return Ok(out);
    }

    fn read_u32_array(&mut self, count: u64) -> Result<Vec<u32>, Read_Error> {
        if count > (self.remaining() / 4) as u64 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "failed to read array of {} elements at offset {}",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        let mut out: Vec<u32> = Vec::with_capacity(count as usize);
        let mut k = 0u64;
        while k < count {
            let mut b = [0u8; 4];
            let mut i = 0usize;
            while i < 4 {
                b[i] = self.data[self.offset + i];
                i += 1;
            }
            self.offset += 4;
            out.push(u32::from_le_bytes(b));
            k += 1;
        }
        return Ok(out);
    }

    fn read_i32_array(&mut self, count: u64) -> Result<Vec<i32>, Read_Error> {
        if count > (self.remaining() / 4) as u64 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "failed to read array of {} elements at offset {}",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        let mut out: Vec<i32> = Vec::with_capacity(count as usize);
        let mut k = 0u64;
        while k < count {
            let mut b = [0u8; 4];
            let mut i = 0usize;
            while i < 4 {
                b[i] = self.data[self.offset + i];
                i += 1;
            }
            self.offset += 4;
            out.push(i32::from_le_bytes(b));
            k += 1;
        }
        return Ok(out);
    }

    fn read_f32_array(&mut self, count: u64) -> Result<Vec<f32>, Read_Error> {
        if count > (self.remaining() / 4) as u64 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "failed to read array of {} elements at offset {}",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        let mut out: Vec<f32> = Vec::with_capacity(count as usize);
        let mut k = 0u64;
        while k < count {
            let mut b = [0u8; 4];
            let mut i = 0usize;
            while i < 4 {
                b[i] = self.data[self.offset + i];
                i += 1;
            }
            self.offset += 4;
            out.push(f32::from_bits(u32::from_le_bytes(b)));
            k += 1;
        }
        return Ok(out);
    }

    fn read_name(&mut self) -> Result<Vec<u8>, Read_Error> {
        let length = self.read_u8()?;
        return self.read_bytes(length as usize);
    }

    fn check_entries(&self, count: u32, min_size: usize) -> Result<(), Read_Error> {
        let remaining = self.remaining();
        if count as u64 > (remaining / min_size) as u64 {
            return Err(self.fail(
                Read_Error::Short_Read,
                format!(
                    "has {} entries at offset {}, more than the rest of the file holds",
                    count, self.offset
                )
                .as_str(),
            ));
        }
        return Ok(());
    }

    fn read_meta_type(&mut self) -> Result<Meta_Value_Type, Read_Error> {
        let raw = self.read_u8()?;
        if raw <= 5 {
            match raw {
                0 => return Ok(Meta_Value_Type::Int64),
                1 => return Ok(Meta_Value_Type::Double),
                2 => return Ok(Meta_Value_Type::Node),
                3 => return Ok(Meta_Value_Type::Text),
                4 => return Ok(Meta_Value_Type::Binary),
                5 => return Ok(Meta_Value_Type::Meta),
                _ => return Ok(Meta_Value_Type::Int64),
            }
        }
        return Err(self.fail(
            Read_Error::Invalid_Data,
            format!("has meta value type {}; maximum is 5", raw).as_str(),
        ));
    }

    fn read_layer_type(&mut self) -> Result<Layer_Data_Type, Read_Error> {
        let raw = self.read_u8()?;
        if raw <= 3 {
            match raw {
                0 => return Ok(Layer_Data_Type::Uint8),
                1 => return Ok(Layer_Data_Type::Int32),
                2 => return Ok(Layer_Data_Type::Float),
                3 => return Ok(Layer_Data_Type::Double),
                _ => return Ok(Layer_Data_Type::Uint8),
            }
        }
        return Err(self.fail(
            Read_Error::Invalid_Data,
            format!("has layer data type {}; maximum is 3", raw).as_str(),
        ));
    }

    fn read_node_type(&mut self) -> Result<Node_Type, Read_Error> {
        let raw = self.read_u8()?;
        if raw <= 2 {
            match raw {
                0 => return Ok(Node_Type::Meta_Only),
                1 => return Ok(Node_Type::Geometry),
                2 => return Ok(Node_Type::Image),
                _ => return Ok(Node_Type::Meta_Only),
            }
        }
        return Err(self.fail(
            Read_Error::Invalid_Data,
            format!("has node type {}; maximum is 2", raw).as_str(),
        ));
    }

    fn read_image_type(&mut self) -> Result<Image_Type, Read_Error> {
        let raw = self.read_u8()?;
        if raw <= 3 {
            return Ok(Image_Type(raw));
        }
        return Err(self.fail(
            Read_Error::Invalid_Data,
            format!("has image type {}; maximum is 3", raw).as_str(),
        ));
    }

    fn read_meta(&mut self, count: u32, depth: usize) -> Result<Vec<Meta>, Read_Error> {
        if depth > MAX_DEPTH {
            return Err(self.fail(
                Read_Error::Max_Depth_Exceeded,
                format!(
                    "nests meta data deeper than {} at offset {}",
                    MAX_DEPTH, self.offset
                )
                .as_str(),
            ));
        }
        self.check_entries(count, 1 + 1 + 4)?;
        let mut entries: Vec<Meta> = Vec::with_capacity(count as usize);
        let mut i = 0u32;
        while i < count {
            let name = self.read_name()?;
            let value_type = self.read_meta_type()?;
            let length = self.read_u32()?;
            let value: Meta_Value;
            match value_type {
                Meta_Value_Type::Int64 => {
                    value = Meta_Value::Int64(self.read_i64_array(length as u64)?)
                }
                Meta_Value_Type::Double => {
                    value = Meta_Value::Double(self.read_f64_array(length as u64)?)
                }
                Meta_Value_Type::Node => {
                    value = Meta_Value::Node(self.read_u32_array(length as u64)?)
                }
                Meta_Value_Type::Text => {
                    value = Meta_Value::Text(self.read_bytes(length as usize)?)
                }
                Meta_Value_Type::Binary => {
                    value = Meta_Value::Binary(self.read_bytes(length as usize)?)
                }
                Meta_Value_Type::Meta => {
                    let nested = self.read_meta(length, depth + 1)?;
                    value = Meta_Value::Meta(nested);
                }
            }
            entries.push(Meta {
                name: name,
                value: value,
            });
            i += 1;
        }
        return Ok(entries);
    }

    fn read_layer_stack(&mut self, capacity: u64) -> Result<Layer_Stack, Read_Error> {
        let count = self.read_u32()?;
        self.check_entries(count, 1 + 1 + 1)?;
        let mut layers: Layer_Stack = Vec::with_capacity(count as usize);
        let mut i = 0u32;
        while i < count {
            let name = self.read_name()?;
            let components = self.read_u8()?;
            let data_type = self.read_layer_type()?;
            let mut data_len_opt = (components as u64).checked_mul(capacity);
            if data_len_opt.is_none() {
                data_len_opt = None;
            }
            let data_len: u64;
            match data_len_opt {
                Some(v) => data_len = v,
                None => data_len = u64::MAX,
            }
            let data: Layer_Data;
            match data_type {
                Layer_Data_Type::Uint8 => {
                    if data_len > self.remaining() as u64 {
                        return Err(self.fail(
                            Read_Error::Short_Read,
                            format!(
                                "failed to read array of {} elements at offset {}",
                                data_len, self.offset
                            )
                            .as_str(),
                        ));
                    }
                    data = Layer_Data::Uint8(self.read_bytes(data_len as usize)?);
                }
                Layer_Data_Type::Int32 => data = Layer_Data::Int32(self.read_i32_array(data_len)?),
                Layer_Data_Type::Float => data = Layer_Data::Float(self.read_f32_array(data_len)?),
                Layer_Data_Type::Double => {
                    data = Layer_Data::Double(self.read_f64_array(data_len)?)
                }
            }
            layers.push(Layer {
                name: name,
                components: components,
                data: data,
            });
            i += 1;
        }
        return Ok(layers);
    }
}

/// Reads the HxA file in `data`, returning an empty file and an error if the input is malformed. Optional diagnostics are printed to stderr when `print_error` is true.
pub fn read(data: &[u8], filename: &str, print_error: bool) -> (File, Option<Read_Error>) {
    let mut r = Reader {
        filename: filename,
        data: data,
        offset: 0,
        print_error: print_error,
    };
    let magic = r.read_u32();
    let magic = match magic {
        Ok(v) => v,
        Err(e) => return (File::default(), Some(e)),
    };
    let version = match r.read_u32() {
        Ok(v) => v,
        Err(e) => return (File::default(), Some(e)),
    };
    let node_count = match r.read_u32() {
        Ok(v) => v,
        Err(e) => return (File::default(), Some(e)),
    };
    if magic != MAGIC_NUMBER {
        let e = r.fail(
            Read_Error::Invalid_Data,
            format!("has invalid magic number 0x{:x}", magic).as_str(),
        );
        return (File::default(), Some(e));
    }
    if version > LATEST_VERSION {
        let e = r.fail(
            Read_Error::Invalid_Data,
            format!(
                "has version {}. Latest supported is {}",
                version, LATEST_VERSION
            )
            .as_str(),
        );
        return (File::default(), Some(e));
    }
    let mut file = File {
        magic_number: magic,
        version: version,
        internal_node_count: node_count,
        backing: Vec::new(),
        nodes: Vec::new(),
    };
    match r.check_entries(node_count, 1 + 4) {
        Ok(()) => {}
        Err(e) => return (File::default(), Some(e)),
    }
    let mut nodes: Vec<Node> = Vec::with_capacity(node_count as usize);
    let mut ni = 0u32;
    while ni < node_count {
        let node_type = match r.read_node_type() {
            Ok(v) => v,
            Err(e) => return (File::default(), Some(e)),
        };
        let meta_count = match r.read_u32() {
            Ok(v) => v,
            Err(e) => return (File::default(), Some(e)),
        };
        let meta_data = match r.read_meta(meta_count, 1) {
            Ok(v) => v,
            Err(e) => return (File::default(), Some(e)),
        };
        let content: Node_Content;
        match node_type {
            Node_Type::Meta_Only => content = Node_Content::Meta_Only,
            Node_Type::Geometry => {
                let vertex_count = match r.read_u32() {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                let vertex_stack = match r.read_layer_stack(vertex_count as u64) {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                let edge_corner_count = match r.read_u32() {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                let corner_stack = match r.read_layer_stack(edge_corner_count as u64) {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                let mut edge_stack: Layer_Stack = Vec::new();
                if version > 2 {
                    edge_stack = match r.read_layer_stack(edge_corner_count as u64) {
                        Ok(v) => v,
                        Err(e) => return (File::default(), Some(e)),
                    };
                }
                let face_count = match r.read_u32() {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                let face_stack = match r.read_layer_stack(face_count as u64) {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                content = Node_Content::Geometry(Node_Geometry {
                    vertex_count: vertex_count,
                    vertex_stack: vertex_stack,
                    edge_corner_count: edge_corner_count,
                    corner_stack: corner_stack,
                    edge_stack: edge_stack,
                    face_count: face_count,
                    face_stack: face_stack,
                });
            }
            Node_Type::Image => {
                let image_type = match r.read_image_type() {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                let mut resolution = [1u32; 3];
                let dims = image_dimensions(image_type);
                let mut d = 0usize;
                while d < dims {
                    let v = match r.read_u32() {
                        Ok(v) => v,
                        Err(e) => return (File::default(), Some(e)),
                    };
                    resolution[d] = v;
                    d += 1;
                }
                let mut img = Node_Image {
                    r#type: image_type,
                    resolution: resolution,
                    image_stack: Vec::new(),
                };
                let (pixels, ok) = image_pixel_count(&img);
                if !ok {
                    let e = r.fail(
                        Read_Error::Invalid_Data,
                        format!("has an image of more than {} pixels", u64::MAX).as_str(),
                    );
                    return (File::default(), Some(e));
                }
                img.image_stack = match r.read_layer_stack(pixels) {
                    Ok(v) => v,
                    Err(e) => return (File::default(), Some(e)),
                };
                content = Node_Content::Image(img);
            }
        }
        nodes.push(Node {
            meta_data: meta_data,
            content: content,
        });
        ni += 1;
    }
    file.nodes = nodes;
    return (file, None);
}

/// Reads an HxA file from disk, keeping the raw bytes in `file.backing`.
pub fn read_from_file(filename: &str, print_error: bool) -> (File, Option<Error>) {
    let data = std::fs::read(filename);
    let bytes: Vec<u8>;
    match data {
        Ok(v) => bytes = v,
        Err(_) => {
            return (
                File::default(),
                Some(Error::Read(Read_Error::Unable_To_Read_File)),
            );
        }
    }
    let (mut file, err) = read(&bytes, filename, print_error);
    match err {
        Some(e) => return (File::default(), Some(Error::Read(e))),
        None => {}
    }
    file.backing = bytes;
    return (file, None);
}

/// Writer cursor used for measuring and encoding.
struct Writer<'a> {
    data: &'a mut [u8],
    offset: usize,
    dummy_pass: bool,
    err: Write_Error,
}

impl<'a> Writer<'a> {
    fn write_raw(&mut self, bytes: &[u8]) {
        let n = bytes.len();
        let limit = isize::MAX as usize;
        if self.offset > limit - n {
            self.offset = limit;
            return;
        }
        if !self.dummy_pass {
            let mut i = 0usize;
            while i < n {
                self.data[self.offset + i] = bytes[i];
                i += 1;
            }
        }
        self.offset += n;
        return;
    }

    fn write_u8(&mut self, v: u8) {
        let b = [v];
        self.write_raw(&b);
        return;
    }

    fn write_u32(&mut self, v: u32) {
        let b = v.to_le_bytes();
        self.write_raw(&b);
        return;
    }

    fn write_i64(&mut self, v: i64) {
        let b = v.to_le_bytes();
        self.write_raw(&b);
        return;
    }

    fn write_f64(&mut self, v: f64) {
        let b = v.to_bits().to_le_bytes();
        self.write_raw(&b);
        return;
    }

    fn write_i32(&mut self, v: i32) {
        let b = v.to_le_bytes();
        self.write_raw(&b);
        return;
    }

    fn write_f32(&mut self, v: f32) {
        let b = v.to_bits().to_le_bytes();
        self.write_raw(&b);
        return;
    }

    fn write_length(&mut self, length: usize) {
        if length as u64 > u32::MAX as u64 {
            self.err = Write_Error::Invalid_Data;
        }
        self.write_u32((length & 0xffff_ffff) as u32);
        return;
    }

    fn write_name(&mut self, name: &[u8]) {
        if name.len() > u8::MAX as usize {
            self.err = Write_Error::Invalid_Data;
        }
        self.write_u8((name.len() & 0xff) as u8);
        self.write_raw(name);
        return;
    }

    fn write_metadata(&mut self, meta_data: &[Meta], depth: usize) {
        if depth > MAX_DEPTH {
            self.err = Write_Error::Invalid_Data;
        }
        self.write_length(meta_data.len());
        let mut i = 0usize;
        while i < meta_data.len() {
            let m = &meta_data[i];
            self.write_name(&m.name);
            match &m.value {
                Meta_Value::Int64(v) => {
                    self.write_u8(Meta_Value_Type::Int64 as u8);
                    self.write_length(v.len());
                    let mut k = 0usize;
                    while k < v.len() {
                        self.write_i64(v[k]);
                        k += 1;
                    }
                }
                Meta_Value::Double(v) => {
                    self.write_u8(Meta_Value_Type::Double as u8);
                    self.write_length(v.len());
                    let mut k = 0usize;
                    while k < v.len() {
                        self.write_f64(v[k]);
                        k += 1;
                    }
                }
                Meta_Value::Node(v) => {
                    self.write_u8(Meta_Value_Type::Node as u8);
                    self.write_length(v.len());
                    let mut k = 0usize;
                    while k < v.len() {
                        self.write_u32(v[k]);
                        k += 1;
                    }
                }
                Meta_Value::Text(v) => {
                    self.write_u8(Meta_Value_Type::Text as u8);
                    self.write_length(v.len());
                    self.write_raw(v);
                }
                Meta_Value::Binary(v) => {
                    self.write_u8(Meta_Value_Type::Binary as u8);
                    self.write_length(v.len());
                    self.write_raw(v);
                }
                Meta_Value::Meta(v) => {
                    self.write_u8(Meta_Value_Type::Meta as u8);
                    self.write_metadata(v, depth + 1);
                }
            }
            i += 1;
        }
        return;
    }
}

/// Writes a layer stack in file order (type byte before layer data).
fn write_layer_stack_exact(w: &mut Writer, layers: &Layer_Stack, capacity: u64) {
    w.write_length(layers.len());
    let mut i = 0usize;
    while i < layers.len() {
        let layer = &layers[i];
        w.write_name(&layer.name);
        w.write_u8(layer.components);
        let data_type: Layer_Data_Type;
        match &layer.data {
            Layer_Data::Uint8(_) => data_type = Layer_Data_Type::Uint8,
            Layer_Data::Int32(_) => data_type = Layer_Data_Type::Int32,
            Layer_Data::Float(_) => data_type = Layer_Data_Type::Float,
            Layer_Data::Double(_) => data_type = Layer_Data_Type::Double,
        }
        w.write_u8(data_type as u8);
        let expected = (layer.components as u64).checked_mul(capacity);
        let count = match &layer.data {
            Layer_Data::Uint8(v) => v.len(),
            Layer_Data::Int32(v) => v.len(),
            Layer_Data::Float(v) => v.len(),
            Layer_Data::Double(v) => v.len(),
        };
        let mut valid = false;
        match expected {
            Some(exp) => {
                if count as u64 == exp {
                    valid = true;
                }
            }
            None => {}
        }
        if !valid {
            w.err = Write_Error::Invalid_Data;
        }
        match &layer.data {
            Layer_Data::Uint8(v) => {
                let mut k = 0usize;
                while k < v.len() {
                    let b = [v[k]];
                    w.write_raw(&b);
                    k += 1;
                }
            }
            Layer_Data::Int32(v) => {
                let mut k = 0usize;
                while k < v.len() {
                    w.write_i32(v[k]);
                    k += 1;
                }
            }
            Layer_Data::Float(v) => {
                let mut k = 0usize;
                while k < v.len() {
                    w.write_f32(v[k]);
                    k += 1;
                }
            }
            Layer_Data::Double(v) => {
                let mut k = 0usize;
                while k < v.len() {
                    w.write_f64(v[k]);
                    k += 1;
                }
            }
        }
        i += 1;
    }
    return;
}

/// Encodes the whole file through `w`.
fn write_internal(w: &mut Writer, file: &File) {
    w.write_u32(MAGIC_NUMBER);
    w.write_u32(LATEST_VERSION);
    w.write_length(file.nodes.len());
    let mut ni = 0usize;
    while ni < file.nodes.len() {
        let node = &file.nodes[ni];
        let node_type: Node_Type;
        match &node.content {
            Node_Content::Meta_Only => node_type = Node_Type::Meta_Only,
            Node_Content::Geometry(_) => node_type = Node_Type::Geometry,
            Node_Content::Image(_) => node_type = Node_Type::Image,
        }
        w.write_u8(node_type as u8);
        w.write_metadata(&node.meta_data, 1);
        match &node.content {
            Node_Content::Meta_Only => {}
            Node_Content::Geometry(content) => {
                w.write_u32(content.vertex_count);
                write_layer_stack_exact(w, &content.vertex_stack, content.vertex_count as u64);
                w.write_u32(content.edge_corner_count);
                write_layer_stack_exact(w, &content.corner_stack, content.edge_corner_count as u64);
                write_layer_stack_exact(w, &content.edge_stack, content.edge_corner_count as u64);
                w.write_u32(content.face_count);
                write_layer_stack_exact(w, &content.face_stack, content.face_count as u64);
            }
            Node_Content::Image(content) => {
                if content.r#type.0 > Image_Type::Image_3D.0 {
                    w.err = Write_Error::Invalid_Data;
                }
                w.write_u8(content.r#type.0);
                let dims = image_dimensions(content.r#type);
                let mut d = 0usize;
                while d < dims {
                    w.write_u32(content.resolution[d]);
                    d += 1;
                }
                let (pixels, ok) = image_pixel_count(content);
                if !ok {
                    w.err = Write_Error::Invalid_Data;
                }
                write_layer_stack_exact(w, &content.image_stack, pixels);
            }
        }
        ni += 1;
    }
    return;
}

/// Measures the encoded size and first validation error.
fn measure(file: &File) -> (usize, Write_Error) {
    let mut empty: [u8; 0] = [];
    let mut w = Writer {
        data: &mut empty,
        offset: 0,
        dummy_pass: true,
        err: Write_Error::None,
    };
    write_internal(&mut w, file);
    return (w.offset, w.err);
}

/// Writes `file` into `buf`, returning the byte count or a write error.
pub fn write(buf: &mut [u8], file: &File) -> (usize, Write_Error) {
    let (n, err) = measure(file);
    if err != Write_Error::None {
        return (0, err);
    }
    if buf.len() < n {
        return (0, Write_Error::Buffer_Too_Small);
    }
    let mut w = Writer {
        data: buf,
        offset: 0,
        dummy_pass: false,
        err: Write_Error::None,
    };
    write_internal(&mut w, file);
    return (w.offset, w.err);
}

/// Returns the number of bytes [`write()`] requires for `file`.
pub fn required_write_size(file: &File) -> usize {
    let (n, _err) = measure(file);
    return n;
}

/// Writes `file` to a path on disk.
pub fn write_to_file(filepath: &str, file: &File) -> Option<Error> {
    let (size, measure_err) = measure(file);
    if measure_err != Write_Error::None {
        return Some(Error::Write(measure_err));
    }
    let mut buf: Vec<u8> = vec![0u8; size];
    let (_n, write_err) = write(&mut buf, file);
    if write_err != Write_Error::None {
        return Some(Error::Write(write_err));
    }
    if std::fs::write(filepath, &buf).is_err() {
        return Some(Error::Write(Write_Error::Failed_File_Write));
    }
    return None;
}

#[cfg(test)]
mod hxa_test;
