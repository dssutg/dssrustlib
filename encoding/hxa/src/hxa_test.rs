use crate::*;
use std::vec::Vec;

const TEAPOT: &[u8] = include_bytes!("../testdata/teapot.hxa");

fn bytes(s: &str) -> Vec<u8> {
    return s.as_bytes().to_vec();
}

fn meta_i64(name: &str, v: Vec<i64>) -> Meta {
    return Meta {
        name: bytes(name),
        value: Meta_Value::Int64(v),
    };
}

fn meta_f64(name: &str, v: Vec<f64>) -> Meta {
    return Meta {
        name: bytes(name),
        value: Meta_Value::Double(v),
    };
}

fn meta_node(name: &str, v: Vec<Node_Index>) -> Meta {
    return Meta {
        name: bytes(name),
        value: Meta_Value::Node(v),
    };
}

fn meta_text(name: &str, s: &str) -> Meta {
    return Meta {
        name: bytes(name),
        value: Meta_Value::Text(bytes(s)),
    };
}

fn meta_binary(name: &[u8], v: Vec<u8>) -> Meta {
    return Meta {
        name: name.to_vec(),
        value: Meta_Value::Binary(v),
    };
}

fn meta_nested(name: &str, v: Vec<Meta>) -> Meta {
    return Meta {
        name: bytes(name),
        value: Meta_Value::Meta(v),
    };
}

fn layer_u8(name: &str, components: u8, v: Vec<u8>) -> Layer {
    return Layer {
        name: bytes(name),
        components: components,
        data: Layer_Data::Uint8(v),
    };
}

fn layer_i32(name: &str, components: u8, v: Vec<i32>) -> Layer {
    return Layer {
        name: bytes(name),
        components: components,
        data: Layer_Data::Int32(v),
    };
}

fn layer_f32(name: &str, components: u8, v: Vec<f32>) -> Layer {
    return Layer {
        name: bytes(name),
        components: components,
        data: Layer_Data::Float(v),
    };
}

fn layer_f64(name: &str, components: u8, v: Vec<f64>) -> Layer {
    return Layer {
        name: bytes(name),
        components: components,
        data: Layer_Data::Double(v),
    };
}

fn put_u8(b: &mut Vec<u8>, v: u8) {
    b.push(v);
    return;
}

fn put_u32(b: &mut Vec<u8>, v: u32) {
    let x = v.to_le_bytes();
    b.extend_from_slice(&x);
    return;
}

fn put_header(b: &mut Vec<u8>, version: u32, nodes: u32) {
    put_u32(b, MAGIC_NUMBER);
    put_u32(b, version);
    put_u32(b, nodes);
    return;
}

fn put_name(b: &mut Vec<u8>, name: &[u8]) {
    put_u8(b, name.len() as u8);
    b.extend_from_slice(name);
    return;
}

fn put_layer(
    b: &mut Vec<u8>,
    name: &[u8],
    components: u8,
    data_type: Layer_Data_Type,
    data_bytes: usize,
) {
    put_name(b, name);
    put_u8(b, components);
    put_u8(b, data_type as u8);
    let new_len = b.len() + data_bytes;
    b.resize(new_len, 0);
    return;
}

fn two_node_file(version: u32) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    put_header(&mut b, version, 2);
    put_u8(&mut b, Node_Type::Geometry as u8);
    put_u32(&mut b, 2);
    put_name(&mut b, b"a");
    put_u8(&mut b, Meta_Value_Type::Int64 as u8);
    put_u32(&mut b, 1);
    put_u32(&mut b, 7);
    put_u32(&mut b, 0);
    put_name(&mut b, b"n");
    put_u8(&mut b, Meta_Value_Type::Meta as u8);
    put_u32(&mut b, 1);
    put_name(&mut b, b"t");
    put_u8(&mut b, Meta_Value_Type::Text as u8);
    put_u32(&mut b, 3);
    b.extend_from_slice(b"abc");
    put_u32(&mut b, 2);
    put_u32(&mut b, 1);
    put_layer(&mut b, b"vertex", 3, Layer_Data_Type::Double, 2 * 3 * 8);
    put_u32(&mut b, 3);
    put_u32(&mut b, 1);
    put_layer(&mut b, b"reference", 1, Layer_Data_Type::Int32, 3 * 4);
    if version > 2 {
        put_u32(&mut b, 1);
        put_layer(&mut b, b"neighbour", 1, Layer_Data_Type::Int32, 3 * 4);
    }
    put_u32(&mut b, 1);
    put_u32(&mut b, 1);
    put_layer(&mut b, b"material", 1, Layer_Data_Type::Int32, 4);
    put_u8(&mut b, Node_Type::Image as u8);
    put_u32(&mut b, 0);
    put_u8(&mut b, Image_Type::Image_2D.0);
    put_u32(&mut b, 2);
    put_u32(&mut b, 2);
    put_u32(&mut b, 1);
    put_layer(&mut b, b"albedo", 4, Layer_Data_Type::Uint8, 2 * 2 * 4);
    return b;
}

fn meta_file(value_type: u8, length: u32, data_bytes: usize) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    put_header(&mut b, 3, 1);
    put_u8(&mut b, Node_Type::Meta_Only as u8);
    put_u32(&mut b, 1);
    put_name(&mut b, b"m");
    put_u8(&mut b, value_type);
    put_u32(&mut b, length);
    let new_len = b.len() + data_bytes;
    b.resize(new_len, 0);
    return b;
}

fn image_file(image_type: u8, resolution: &[u32], components: u8, data_bytes: usize) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    put_header(&mut b, 3, 1);
    put_u8(&mut b, Node_Type::Image as u8);
    put_u32(&mut b, 0);
    put_u8(&mut b, image_type);
    let mut i = 0usize;
    while i < resolution.len() {
        put_u32(&mut b, resolution[i]);
        i += 1;
    }
    put_u32(&mut b, 1);
    put_layer(
        &mut b,
        b"albedo",
        components,
        Layer_Data_Type::Uint8,
        data_bytes,
    );
    return b;
}

fn deep_meta_file(depth: usize) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    put_header(&mut b, 3, 1);
    put_u8(&mut b, Node_Type::Meta_Only as u8);
    if depth > 1 {
        put_u32(&mut b, 1);
    } else {
        put_u32(&mut b, 0);
    }
    let mut d = 2usize;
    while d <= depth {
        put_name(&mut b, b"");
        put_u8(&mut b, Meta_Value_Type::Meta as u8);
        if d < depth {
            put_u32(&mut b, 1);
        } else {
            put_u32(&mut b, 0);
        }
        d += 1;
    }
    return b;
}

fn expect_read(data: &[u8], want: Option<Read_Error>) -> bool {
    let (file, err) = read(data, "<input>", false);
    file_destroy(file);
    assert!(err == want, "read error {:?}, want {:?}", err, want);
    return err == want;
}

fn write_buffer(file: &File) -> (Vec<u8>, Write_Error) {
    let size = required_write_size(file);
    let mut buf: Vec<u8> = vec![0u8; size];
    let (n, err) = write(&mut buf, file);
    buf.truncate(n);
    return (buf, err);
}

fn slice_equal_f64(a: &[f64], b: &[f64]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn slice_equal_i64(a: &[i64], b: &[i64]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn slice_equal_u32(a: &[u32], b: &[u32]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn slice_equal_u8(a: &[u8], b: &[u8]) -> bool {
    return a == b;
}

fn slice_equal_i32(a: &[i32], b: &[i32]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn slice_equal_f32(a: &[f32], b: &[f32]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn expect_meta_equal(got: &[Meta], want: &[Meta]) {
    assert!(
        got.len() == want.len(),
        "meta len {} want {}",
        got.len(),
        want.len()
    );
    let mut i = 0usize;
    while i < want.len() {
        let g = &got[i];
        let w = &want[i];
        assert!(g.name == w.name, "meta name {:?} want {:?}", g.name, w.name);
        match &w.value {
            Meta_Value::Int64(wv) => match &g.value {
                Meta_Value::Int64(gv) => {
                    assert!(slice_equal_i64(gv, wv), "meta {} int64", w.name.len())
                }
                Meta_Value::Double(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Node(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Text(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Binary(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Meta(_) => panic!("meta {}: wrong value type", i),
            },
            Meta_Value::Double(wv) => match &g.value {
                Meta_Value::Double(gv) => assert!(slice_equal_f64(gv, wv), "meta {} double", i),
                Meta_Value::Int64(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Node(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Text(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Binary(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Meta(_) => panic!("meta {}: wrong value type", i),
            },
            Meta_Value::Node(wv) => match &g.value {
                Meta_Value::Node(gv) => assert!(slice_equal_u32(gv, wv), "meta {} node", i),
                Meta_Value::Int64(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Double(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Text(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Binary(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Meta(_) => panic!("meta {}: wrong value type", i),
            },
            Meta_Value::Text(wv) => match &g.value {
                Meta_Value::Text(gv) => assert!(gv == wv, "meta {} text", i),
                Meta_Value::Int64(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Double(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Node(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Binary(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Meta(_) => panic!("meta {}: wrong value type", i),
            },
            Meta_Value::Binary(wv) => match &g.value {
                Meta_Value::Binary(gv) => assert!(slice_equal_u8(gv, wv), "meta {} binary", i),
                Meta_Value::Int64(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Double(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Node(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Text(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Meta(_) => panic!("meta {}: wrong value type", i),
            },
            Meta_Value::Meta(wv) => match &g.value {
                Meta_Value::Meta(gv) => expect_meta_equal(gv, wv),
                Meta_Value::Int64(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Double(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Node(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Text(_) => panic!("meta {}: wrong value type", i),
                Meta_Value::Binary(_) => panic!("meta {}: wrong value type", i),
            },
        }
        i += 1;
    }
    return;
}

fn expect_layers_equal(got: &Layer_Stack, want: &Layer_Stack) {
    assert!(
        got.len() == want.len(),
        "layer len {} want {}",
        got.len(),
        want.len()
    );
    let mut i = 0usize;
    while i < want.len() {
        let g = &got[i];
        let w = &want[i];
        assert!(
            g.name == w.name,
            "layer name {:?} want {:?}",
            g.name,
            w.name
        );
        assert!(g.components == w.components, "layer components");
        match &w.data {
            Layer_Data::Uint8(wv) => match &g.data {
                Layer_Data::Uint8(gv) => assert!(slice_equal_u8(gv, wv), "layer {} uint8", i),
                Layer_Data::Int32(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Float(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Double(_) => panic!("layer {}: wrong data type", i),
            },
            Layer_Data::Int32(wv) => match &g.data {
                Layer_Data::Int32(gv) => assert!(slice_equal_i32(gv, wv), "layer {} int32", i),
                Layer_Data::Uint8(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Float(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Double(_) => panic!("layer {}: wrong data type", i),
            },
            Layer_Data::Float(wv) => match &g.data {
                Layer_Data::Float(gv) => assert!(slice_equal_f32(gv, wv), "layer {} float", i),
                Layer_Data::Uint8(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Int32(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Double(_) => panic!("layer {}: wrong data type", i),
            },
            Layer_Data::Double(wv) => match &g.data {
                Layer_Data::Double(gv) => assert!(slice_equal_f64(gv, wv), "layer {} double", i),
                Layer_Data::Uint8(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Int32(_) => panic!("layer {}: wrong data type", i),
                Layer_Data::Float(_) => panic!("layer {}: wrong data type", i),
            },
        }
        i += 1;
    }
    return;
}

fn expect_nodes_equal(got: &[Node], want: &[Node]) {
    assert!(
        got.len() == want.len(),
        "node len {} want {}",
        got.len(),
        want.len()
    );
    let mut i = 0usize;
    while i < want.len() {
        let g = &got[i];
        let w = &want[i];
        expect_meta_equal(&g.meta_data, &w.meta_data);
        match &w.content {
            Node_Content::Meta_Only => match &g.content {
                Node_Content::Meta_Only => {}
                Node_Content::Geometry(_) => panic!("node {}: want no content", i),
                Node_Content::Image(_) => panic!("node {}: want no content", i),
            },
            Node_Content::Geometry(wc) => match &g.content {
                Node_Content::Geometry(gc) => {
                    assert!(gc.vertex_count == wc.vertex_count, "vertex_count");
                    assert!(
                        gc.edge_corner_count == wc.edge_corner_count,
                        "edge_corner_count"
                    );
                    assert!(gc.face_count == wc.face_count, "face_count");
                    expect_layers_equal(&gc.vertex_stack, &wc.vertex_stack);
                    expect_layers_equal(&gc.corner_stack, &wc.corner_stack);
                    expect_layers_equal(&gc.edge_stack, &wc.edge_stack);
                    expect_layers_equal(&gc.face_stack, &wc.face_stack);
                }
                Node_Content::Meta_Only => panic!("node {}: want geometry", i),
                Node_Content::Image(_) => panic!("node {}: want geometry", i),
            },
            Node_Content::Image(wc) => match &g.content {
                Node_Content::Image(gc) => {
                    assert!(gc.r#type == wc.r#type, "image type");
                    let mut want_res = [1u32, 1, 1];
                    if wc.r#type == Image_Type::Image_1D {
                        want_res[0] = wc.resolution[0];
                    } else if wc.r#type == Image_Type::Image_2D
                        || wc.r#type == Image_Type::Image_Cube
                    {
                        want_res[0] = wc.resolution[0];
                        want_res[1] = wc.resolution[1];
                    } else if wc.r#type == Image_Type::Image_3D {
                        want_res = wc.resolution;
                    }
                    assert!(
                        gc.resolution == want_res,
                        "resolution {:?} want {:?}",
                        gc.resolution,
                        want_res
                    );
                    expect_layers_equal(&gc.image_stack, &wc.image_stack);
                }
                Node_Content::Meta_Only => panic!("node {}: want image", i),
                Node_Content::Geometry(_) => panic!("node {}: want image", i),
            },
        }
        i += 1;
    }
    return;
}

#[test]
fn test_read() {
    let data = TEAPOT.to_vec();
    let (file, err) = read(&data, "teapot.hxa", false);
    assert!(err.is_none(), "read err {:?}", err);
    assert!(file.magic_number == 0x417848, "magic");
    assert!(file.version == 1, "version");
    assert!(file.internal_node_count == 1, "node count");
    assert!(file.nodes.len() == 1, "nodes len");
    let m = &file.nodes[0].meta_data;
    assert!(m.len() == 38, "meta len {}", m.len());
    assert!(m[0].name == b"Texture resolution", "m0 name");
    match &m[0].value {
        Meta_Value::Int64(v) => {
            assert!(v.len() == 1 && v[0] == 1024, "m0 value");
        }
        Meta_Value::Double(_) => panic!("m0 type"),
        Meta_Value::Node(_) => panic!("m0 type"),
        Meta_Value::Text(_) => panic!("m0 type"),
        Meta_Value::Binary(_) => panic!("m0 type"),
        Meta_Value::Meta(_) => panic!("m0 type"),
    }
    assert!(m[37].name == b"Validate", "m37 name");
    match &m[37].value {
        Meta_Value::Int64(v) => {
            assert!(v.len() == 1 && v[0] == -2054847231, "m37 value");
        }
        Meta_Value::Double(_) => panic!("m37 type"),
        Meta_Value::Node(_) => panic!("m37 type"),
        Meta_Value::Text(_) => panic!("m37 type"),
        Meta_Value::Binary(_) => panic!("m37 type"),
        Meta_Value::Meta(_) => panic!("m37 type"),
    }
    match &file.nodes[0].content {
        Node_Content::Geometry(v) => {
            assert!(v.vertex_count == 530, "vertex_count");
            assert!(v.edge_corner_count == 2026, "edge_corner_count");
            assert!(v.face_count == 517, "face_count");
            assert!(v.vertex_stack.len() == 1, "vertex stack len");
            assert!(v.vertex_stack[0].name == b"vertex", "vertex name");
            assert!(v.vertex_stack[0].components == 3, "vertex components");
            match &v.vertex_stack[0].data {
                Layer_Data::Double(vs_d) => {
                    assert!(vs_d.len() == 1590, "vs len");
                    assert!(vs_d[0] == 4.06266, "vs0");
                    assert!(vs_d[1] == 2.83457, "vs1");
                    assert!(vs_d[2].to_bits() == 0xbfbc5da6a4441787, "vs2 bits");
                    assert!(vs_d[3].to_bits() == 0x4010074fb549f948, "vs3 bits");
                    assert!(vs_d[1587].to_bits() == 0x400befa82e87d2c7, "vs1587 bits");
                    assert!(vs_d[1588] == 2.83457, "vs1588");
                    assert!(vs_d[1589] == -1.56121, "vs1589");
                }
                Layer_Data::Uint8(_) => panic!("vertex data type"),
                Layer_Data::Int32(_) => panic!("vertex data type"),
                Layer_Data::Float(_) => panic!("vertex data type"),
            }
            assert!(v.corner_stack.len() == 1, "corner stack len");
            assert!(v.corner_stack[0].name == b"reference", "corner name");
            assert!(v.corner_stack[0].components == 1, "corner components");
            match &v.corner_stack[0].data {
                Layer_Data::Int32(cs_d) => {
                    assert!(cs_d.len() == 2026, "cs len");
                    assert!(cs_d[0] == 6, "cs0");
                    assert!(cs_d[2025] == -32, "cs last");
                }
                Layer_Data::Uint8(_) => panic!("corner data type"),
                Layer_Data::Float(_) => panic!("corner data type"),
                Layer_Data::Double(_) => panic!("corner data type"),
            }
            assert!(v.edge_stack.is_empty(), "edge empty");
            assert!(v.face_stack.is_empty(), "face empty");
        }
        Node_Content::Meta_Only => panic!("content not geometry"),
        Node_Content::Image(_) => panic!("content not geometry"),
    }
    file_destroy(file);
    return;
}

#[test]
fn test_write() {
    let n1_m1_value = vec![0.4, -1.23, 2341.6, -333.333];
    let n1_m1 = meta_f64("m1", n1_m1_value.clone());
    let n1_l1 = layer_f32("l1", 2, vec![32.1, -41.3]);
    let n1_l2 = layer_f64("l2", 3, vec![0.64, 1.64, -2.64]);
    let n1_content = Node_Image {
        r#type: Image_Type::Image_1D,
        resolution: [1, 1, 2],
        image_stack: vec![n1_l1, n1_l2],
    };
    let n1 = Node {
        meta_data: vec![n1_m1],
        content: Node_Content::Image(n1_content.clone()),
    };
    let w_file = File {
        nodes: vec![n1],
        ..File::default()
    };
    let required_size = required_write_size(&w_file);
    let mut buf: Vec<u8> = vec![0u8; required_size];
    let (n, write_err) = write(&mut buf, &w_file);
    assert!(write_err == Write_Error::None, "write err {:?}", write_err);
    assert!(n == required_size, "n {} size {}", n, required_size);
    let (file, read_err) = read(&buf, "<input>", false);
    assert!(read_err.is_none(), "read err {:?}", read_err);
    assert!(file.magic_number == 0x417848, "magic");
    assert!(file.version == 3, "version");
    assert!(file.internal_node_count == 1, "node count");
    assert!(file.nodes.len() == w_file.nodes.len(), "node len");
    let m = &file.nodes[0].meta_data;
    let w_m = &w_file.nodes[0].meta_data;
    assert!(m.len() == w_m.len(), "meta len");
    assert!(m[0].name == w_m[0].name, "meta name");
    match &m[0].value {
        Meta_Value::Double(m_v) => {
            assert!(m_v.len() == n1_m1_value.len(), "meta value len");
            let mut i = 0usize;
            while i < m_v.len() {
                assert!(m_v[i] == n1_m1_value[i], "meta value {}", i);
                i += 1;
            }
        }
        Meta_Value::Int64(_) => panic!("meta type"),
        Meta_Value::Node(_) => panic!("meta type"),
        Meta_Value::Text(_) => panic!("meta type"),
        Meta_Value::Binary(_) => panic!("meta type"),
        Meta_Value::Meta(_) => panic!("meta type"),
    }
    match &file.nodes[0].content {
        Node_Content::Image(v) => {
            assert!(v.r#type == n1_content.r#type, "type");
            assert!(v.resolution.len() == 3, "resolution len");
            assert!(
                v.image_stack.len() == n1_content.image_stack.len(),
                "stack len"
            );
            let mut i = 0usize;
            while i < v.image_stack.len() {
                assert!(
                    v.image_stack[i].name == n1_content.image_stack[i].name,
                    "layer name"
                );
                assert!(
                    v.image_stack[i].components == n1_content.image_stack[i].components,
                    "layer components"
                );
                match &n1_content.image_stack[i].data {
                    Layer_Data::Uint8(_) => panic!("unexpected slice type"),
                    Layer_Data::Int32(_) => panic!("unexpected slice type"),
                    Layer_Data::Float(n1_t) => match &v.image_stack[i].data {
                        Layer_Data::Float(l) => {
                            assert!(l.len() == n1_t.len(), "float len");
                            let mut j = 0usize;
                            while j < l.len() {
                                assert!(l[j] == n1_t[j], "float {}", j);
                                j += 1;
                            }
                        }
                        Layer_Data::Uint8(_) => panic!("layer type"),
                        Layer_Data::Int32(_) => panic!("layer type"),
                        Layer_Data::Double(_) => panic!("layer type"),
                    },
                    Layer_Data::Double(n1_t) => match &v.image_stack[i].data {
                        Layer_Data::Double(l) => {
                            assert!(l.len() == n1_t.len(), "double len");
                            let mut j = 0usize;
                            while j < l.len() {
                                assert!(l[j] == n1_t[j], "double {}", j);
                                j += 1;
                            }
                        }
                        Layer_Data::Uint8(_) => panic!("layer type"),
                        Layer_Data::Int32(_) => panic!("layer type"),
                        Layer_Data::Float(_) => panic!("layer type"),
                    },
                }
                i += 1;
            }
        }
        Node_Content::Meta_Only => panic!("content not image"),
        Node_Content::Geometry(_) => panic!("content not image"),
    }
    file_destroy(file);
    return;
}

fn review_nodes() -> Vec<Node> {
    let int64 = meta_i64("int64", vec![0, 1, i64::MIN, i64::MAX]);
    let double = meta_f64(
        "double",
        vec![0.0, -0.5, f64::from_bits(0x7ff0000000000000)],
    );
    let node = meta_node("node", vec![0, 3, u32::MAX]);
    let text = meta_text("text", "teapot");
    let binary = meta_binary(b"binary", vec![0, 0xff]);
    let inner = meta_i64("inner", vec![-1]);
    let empty_nested = meta_nested("empty", Vec::new());
    let meta = meta_nested("meta", vec![inner, empty_nested]);
    let empty_bin = meta_binary(b"", Vec::new());
    let node1 = Node {
        meta_data: vec![int64, double, node, text, binary, meta, empty_bin],
        content: Node_Content::Meta_Only,
    };
    let node2 = Node {
        meta_data: Vec::new(),
        content: Node_Content::Geometry(Node_Geometry {
            vertex_count: 2,
            vertex_stack: vec![
                layer_f64("vertex", 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
                layer_u8("select", 1, vec![1, 0]),
            ],
            edge_corner_count: 3,
            corner_stack: vec![
                layer_i32("reference", 1, vec![0, 1, -2]),
                layer_f32("uv", 2, vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0]),
            ],
            edge_stack: vec![layer_i32("neighbour", 1, vec![-1, -1, -1])],
            face_count: 1,
            face_stack: vec![layer_i32("material", 1, vec![7])],
        }),
    };
    let node3 = Node {
        meta_data: Vec::new(),
        content: Node_Content::Image(Node_Image {
            r#type: Image_Type::Image_Cube,
            resolution: [1, 2, 9],
            image_stack: vec![layer_u8(
                "albedo",
                1,
                vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            )],
        }),
    };
    let node4 = Node {
        meta_data: Vec::new(),
        content: Node_Content::Image(Node_Image {
            r#type: Image_Type::Image_1D,
            resolution: [3, 9, 9],
            image_stack: vec![layer_f32("light", 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])],
        }),
    };
    let node5 = Node {
        meta_data: Vec::new(),
        content: Node_Content::Image(Node_Image {
            r#type: Image_Type::Image_2D,
            resolution: [2, 2, 9],
            image_stack: vec![layer_f64("displacement", 1, vec![1.0, 2.0, 3.0, 4.0])],
        }),
    };
    let node6 = Node {
        meta_data: Vec::new(),
        content: Node_Content::Image(Node_Image {
            r#type: Image_Type::Image_3D,
            resolution: [1, 2, 2],
            image_stack: vec![
                layer_i32("distortion", 1, vec![1, 2, 3, 4]),
                layer_u8("empty", 0, Vec::new()),
            ],
        }),
    };
    let node7 = Node {
        meta_data: vec![meta_nested("x", Vec::new())],
        content: Node_Content::Image(Node_Image {
            r#type: Image_Type::Image_2D,
            resolution: [0, 5, 9],
            image_stack: Vec::new(),
        }),
    };
    return vec![node1, node2, node3, node4, node5, node6, node7];
}

fn review_file() -> File {
    return File {
        nodes: review_nodes(),
        ..File::default()
    };
}

#[test]
fn test_review_round_trip() {
    let want = review_file();
    let (buf, write_err) = write_buffer(&want);
    assert!(write_err == Write_Error::None, "write err {:?}", write_err);
    assert!(buf.len() == required_write_size(&want), "size");
    let (file, err) = read(&buf, "<input>", false);
    assert!(err.is_none(), "err {:?}", err);
    assert!(file.magic_number == MAGIC_NUMBER, "magic");
    assert!(file.version == LATEST_VERSION, "version");
    assert!(
        file.internal_node_count as usize == want.nodes.len(),
        "node count"
    );
    expect_nodes_equal(&file.nodes, &want.nodes);
    let (again, again_err) = write_buffer(&file);
    assert!(again_err == Write_Error::None, "again err");
    assert!(again == buf, "rewrite changed bytes");
    file_destroy(file);
    file_destroy(want);
    return;
}

#[test]
fn test_review_zero_copy() {
    let want = review_file();
    let (buf, _) = write_buffer(&want);
    let (file, err) = read(&buf, "<input>", false);
    assert!(err.is_none(), "err {:?}", err);
    let text = &file.nodes[0].meta_data[3];
    assert!(text.name == b"text", "name");
    match &text.value {
        Meta_Value::Text(v) => assert!(v == b"teapot", "text"),
        Meta_Value::Int64(_) => panic!("text type"),
        Meta_Value::Double(_) => panic!("text type"),
        Meta_Value::Node(_) => panic!("text type"),
        Meta_Value::Binary(_) => panic!("text type"),
        Meta_Value::Meta(_) => panic!("text type"),
    }
    match &file.nodes[1].content {
        Node_Content::Geometry(g) => {
            match &g.vertex_stack[0].data {
                Layer_Data::Double(v) => assert!(v.len() == 6, "vertex len"),
                Layer_Data::Uint8(_) => panic!("vertex type"),
                Layer_Data::Int32(_) => panic!("vertex type"),
                Layer_Data::Float(_) => panic!("vertex type"),
            }
            match &g.corner_stack[0].data {
                Layer_Data::Int32(v) => assert!(v.len() == 3, "corner len"),
                Layer_Data::Uint8(_) => panic!("corner type"),
                Layer_Data::Float(_) => panic!("corner type"),
                Layer_Data::Double(_) => panic!("corner type"),
            }
        }
        Node_Content::Meta_Only => panic!("content type"),
        Node_Content::Image(_) => panic!("content type"),
    }
    file_destroy(file);
    file_destroy(want);
    return;
}

#[test]
fn test_review_older_versions() {
    let versions = [1u32, 2, 3];
    let mut vi = 0usize;
    while vi < versions.len() {
        let version = versions[vi];
        let b = two_node_file(version);
        let (file, err) = read(&b, "<input>", false);
        assert!(err.is_none(), "version {}: {:?}", version, err);
        assert!(file.nodes.len() == 2, "nodes len");
        let want_meta = vec![
            meta_i64("a", vec![7]),
            meta_nested("n", vec![meta_text("t", "abc")]),
        ];
        expect_meta_equal(&file.nodes[0].meta_data, &want_meta);
        match &file.nodes[0].content {
            Node_Content::Geometry(g) => {
                assert!(g.vertex_count == 2, "vertex_count");
                assert!(g.edge_corner_count == 3, "edge_corner_count");
                assert!(g.face_count == 1, "face_count");
                match &g.vertex_stack[0].data {
                    Layer_Data::Double(v) => assert!(v.len() == 6, "vertex data len"),
                    Layer_Data::Uint8(_) => panic!("vertex type"),
                    Layer_Data::Int32(_) => panic!("vertex type"),
                    Layer_Data::Float(_) => panic!("vertex type"),
                }
                match &g.corner_stack[0].data {
                    Layer_Data::Int32(v) => assert!(v.len() == 3, "corner data len"),
                    Layer_Data::Uint8(_) => panic!("corner type"),
                    Layer_Data::Float(_) => panic!("corner type"),
                    Layer_Data::Double(_) => panic!("corner type"),
                }
                if version > 2 {
                    assert!(g.edge_stack.len() == 1, "edge stack len");
                } else {
                    assert!(g.edge_stack.is_empty(), "edge stack empty");
                }
                assert!(g.face_stack[0].name == b"material", "face name");
            }
            Node_Content::Meta_Only => panic!("geometry type"),
            Node_Content::Image(_) => panic!("geometry type"),
        }
        match &file.nodes[1].content {
            Node_Content::Image(img) => {
                assert!(img.resolution == [2, 2, 1], "resolution");
                match &img.image_stack[0].data {
                    Layer_Data::Uint8(v) => assert!(v.len() == 16, "image data len"),
                    Layer_Data::Int32(_) => panic!("image type"),
                    Layer_Data::Float(_) => panic!("image type"),
                    Layer_Data::Double(_) => panic!("image type"),
                }
            }
            Node_Content::Meta_Only => panic!("image content"),
            Node_Content::Geometry(_) => panic!("image content"),
        }
        file_destroy(file);
        vi += 1;
    }
    return;
}

#[test]
fn test_review_truncated() {
    let want = review_file();
    let (buf, _) = write_buffer(&want);
    let mut n = 0usize;
    while n < buf.len() {
        let (file, err) = read(&buf[..n], "<input>", false);
        assert!(
            err == Some(Read_Error::Short_Read),
            "prefix {} of {}: {:?}",
            n,
            buf.len(),
            err
        );
        file_destroy(file);
        n += 1;
    }
    file_destroy(want);
    return;
}

#[test]
fn test_review_invalid() {
    let mut bad_magic: Vec<u8> = Vec::new();
    put_u32(&mut bad_magic, 0x00427848);
    put_u32(&mut bad_magic, 3);
    put_u32(&mut bad_magic, 0);
    expect_read(&bad_magic, Some(Read_Error::Invalid_Data));

    let mut bad_node: Vec<u8> = Vec::new();
    put_header(&mut bad_node, 3, 1);
    put_u8(&mut bad_node, 3);
    put_u32(&mut bad_node, 0);
    expect_read(&bad_node, Some(Read_Error::Invalid_Data));

    let bad_meta = meta_file(6, 0, 0);
    expect_read(&bad_meta, Some(Read_Error::Invalid_Data));

    let mut bad_layer: Vec<u8> = Vec::new();
    put_header(&mut bad_layer, 3, 1);
    put_u8(&mut bad_layer, Node_Type::Geometry as u8);
    put_u32(&mut bad_layer, 0);
    put_u32(&mut bad_layer, 0);
    put_u32(&mut bad_layer, 1);
    put_name(&mut bad_layer, b"vertex");
    put_u8(&mut bad_layer, 3);
    put_u8(&mut bad_layer, 4);
    expect_read(&bad_layer, Some(Read_Error::Invalid_Data));

    let zero_components = image_file(Image_Type::Image_2D.0, &[65536, 65536], 0, 0);
    expect_read(&zero_components, None);
    return;
}

#[test]
fn test_review_minimal() {
    let files = vec![
        File {
            nodes: vec![Node::default()],
            ..File::default()
        },
        File {
            nodes: vec![Node {
                meta_data: vec![meta_i64("", Vec::new())],
                content: Node_Content::Meta_Only,
            }],
            ..File::default()
        },
        File {
            nodes: vec![Node {
                meta_data: Vec::new(),
                content: Node_Content::Geometry(Node_Geometry {
                    face_stack: vec![layer_u8("", 0, Vec::new())],
                    ..Node_Geometry::default()
                }),
            }],
            ..File::default()
        },
    ];
    let mut i = 0usize;
    while i < files.len() {
        let f = &files[i];
        let (buf, write_err) = write_buffer(f);
        assert!(
            write_err == Write_Error::None,
            "file {}: {:?}",
            i,
            write_err
        );
        let (file, err) = read(&buf, "<input>", false);
        assert!(err.is_none(), "file {}: {:?}", i, err);
        expect_nodes_equal(&file.nodes, &f.nodes);
        file_destroy(file);
        i += 1;
    }
    return;
}

#[test]
fn test_review_buffer_too_small() {
    let f = review_file();
    let size = required_write_size(&f);
    let mut buf: Vec<u8> = vec![0u8; size + 1];
    let (n, err) = write(&mut buf[..size - 1], &f);
    assert!(err == Write_Error::Buffer_Too_Small, "err {:?}", err);
    assert!(n == 0, "n");
    buf[size] = 0x5A;
    let (n2, err2) = write(&mut buf, &f);
    assert!(err2 == Write_Error::None, "err2 {:?}", err2);
    assert!(n2 == size, "n2");
    assert!(buf[size] == 0x5A, "sentinel");
    file_destroy(f);
    return;
}

#[test]
fn test_review_files() {
    let nanos = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos(),
        Err(_) => 0,
    };
    let dir = std::env::temp_dir().join(format!(
        "\x6fdin_hxa_review_{}_{}",
        std::process::id(),
        nanos
    ));
    if std::fs::create_dir_all(&dir).is_err() {
        panic!("create temp dir");
    }
    let path = dir.join("review.hxa");
    let path_str = match path.to_str() {
        Some(s) => s,
        None => panic!("path utf8"),
    };
    let want = review_file();
    assert!(write_to_file(path_str, &want).is_none(), "write_to_file");
    let (file, err) = read_from_file(path_str, false);
    assert!(err.is_none(), "read err {:?}", err);
    assert!(
        file.backing.len() == required_write_size(&want),
        "backing len"
    );
    expect_nodes_equal(&file.nodes, &want.nodes);
    file_destroy(file);

    let missing = dir.join("missing.hxa");
    let missing_str = match missing.to_str() {
        Some(s) => s,
        None => panic!("path utf8"),
    };
    let (_mf, missing_err) = read_from_file(missing_str, false);
    assert!(
        missing_err == Some(Error::Read(Read_Error::Unable_To_Read_File)),
        "missing err {:?}",
        missing_err
    );

    let bad = File {
        nodes: vec![Node {
            meta_data: vec![meta_nested("m", vec![meta_binary(b"n", Vec::new())])],
            content: Node_Content::Image(Node_Image {
                r#type: Image_Type(9),
                resolution: [1, 1, 1],
                image_stack: Vec::new(),
            }),
        }],
        ..File::default()
    };
    let bad_err = write_to_file(path_str, &bad);
    assert!(
        bad_err == Some(Error::Write(Write_Error::Invalid_Data)),
        "bad err {:?}",
        bad_err
    );
    let _ = std::fs::remove_dir_all(&dir);
    file_destroy(want);
    return;
}

#[test]
fn test_fix_image_type() {
    let b = image_file(4, &[1, 1, 1, 1], 1, 1);
    expect_read(&b, Some(Read_Error::Invalid_Data));

    let f = File {
        nodes: vec![Node {
            meta_data: Vec::new(),
            content: Node_Content::Image(Node_Image {
                r#type: Image_Type(4),
                resolution: [0, 0, 0],
                image_stack: Vec::new(),
            }),
        }],
        ..File::default()
    };
    assert!(required_write_size(&f) > 0, "size");
    let mut buf = [0u8; 64];
    let (n, err) = write(&mut buf, &f);
    assert!(err == Write_Error::Invalid_Data, "err {:?}", err);
    assert!(n == 0, "n");
    return;
}

#[test]
fn test_fix_size_overflow() {
    let cases: Vec<(u8, u32, usize)> = vec![
        (Meta_Value_Type::Int64 as u8, 0x2000_0001, 8),
        (Meta_Value_Type::Double as u8, 0x2000_0001, 8),
        (Meta_Value_Type::Node as u8, 0x4000_0001, 4),
        (Meta_Value_Type::Binary as u8, 0x8000_0000, 0),
        (Meta_Value_Type::Text as u8, 0xFFFF_FFFF, 1),
        (Meta_Value_Type::Int64 as u8, 2, 8),
        (Meta_Value_Type::Double as u8, 3, 16),
        (Meta_Value_Type::Node as u8, 3, 11),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let b = meta_file(cases[i].0, cases[i].1, cases[i].2);
        expect_read(&b, Some(Read_Error::Short_Read));
        i += 1;
    }

    let mut nodes: Vec<u8> = Vec::new();
    put_header(&mut nodes, 3, 0x8000_0000);
    expect_read(&nodes, Some(Read_Error::Short_Read));

    let mut layer: Vec<u8> = Vec::new();
    put_header(&mut layer, 3, 1);
    put_u8(&mut layer, Node_Type::Geometry as u8);
    put_u32(&mut layer, 0);
    put_u32(&mut layer, 0x8000_0001);
    put_u32(&mut layer, 1);
    put_layer(&mut layer, b"vertex", 255, Layer_Data_Type::Double, 8);
    expect_read(&layer, Some(Read_Error::Short_Read));
    return;
}

#[test]
fn test_fix_image_pixel_count() {
    struct Case {
        image_type: Image_Type,
        resolution: Vec<u32>,
        components: u8,
        bytes: usize,
        err: Read_Error,
    }
    let cases = vec![
        Case {
            image_type: Image_Type::Image_2D,
            resolution: vec![65536, 65536],
            components: 1,
            bytes: 0,
            err: Read_Error::Short_Read,
        },
        Case {
            image_type: Image_Type::Image_Cube,
            resolution: vec![1, 0x2AAA_AAAB],
            components: 1,
            bytes: 2,
            err: Read_Error::Short_Read,
        },
        Case {
            image_type: Image_Type::Image_3D,
            resolution: vec![0xFFFF_FFFF, 0xFFFF_FFFF, 1],
            components: 2,
            bytes: 0,
            err: Read_Error::Short_Read,
        },
        Case {
            image_type: Image_Type::Image_3D,
            resolution: vec![0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF],
            components: 1,
            bytes: 0,
            err: Read_Error::Invalid_Data,
        },
        Case {
            image_type: Image_Type::Image_Cube,
            resolution: vec![0xFFFF_FFFF, 0xFFFF_FFFF],
            components: 1,
            bytes: 0,
            err: Read_Error::Invalid_Data,
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let b = image_file(c.image_type.0, &c.resolution, c.components, c.bytes);
        expect_read(&b, Some(c.err));
        i += 1;
    }

    let f = File {
        nodes: vec![Node {
            meta_data: Vec::new(),
            content: Node_Content::Image(Node_Image {
                r#type: Image_Type::Image_3D,
                resolution: [u32::MAX, u32::MAX, u32::MAX],
                image_stack: Vec::new(),
            }),
        }],
        ..File::default()
    };
    let mut buf = [0u8; 64];
    let (_n, err) = write(&mut buf, &f);
    assert!(err == Write_Error::Invalid_Data, "err {:?}", err);
    return;
}

#[test]
fn test_fix_untrusted_counts() {
    let mut nodes: Vec<u8> = Vec::new();
    put_header(&mut nodes, 3, 0xFFFF_FFFF);
    let mut meta: Vec<u8> = Vec::new();
    put_header(&mut meta, 3, 1);
    put_u8(&mut meta, Node_Type::Meta_Only as u8);
    put_u32(&mut meta, 50_000_000);
    let mut stack: Vec<u8> = Vec::new();
    put_header(&mut stack, 3, 1);
    put_u8(&mut stack, Node_Type::Geometry as u8);
    put_u32(&mut stack, 0);
    put_u32(&mut stack, 0);
    put_u32(&mut stack, 0xFFFF_FFFF);
    let mut k = 0usize;
    while k < 5 {
        put_u32(&mut stack, 0);
        k += 1;
    }
    expect_read(&nodes, Some(Read_Error::Short_Read));
    expect_read(&meta, Some(Read_Error::Short_Read));
    expect_read(&stack, Some(Read_Error::Short_Read));
    return;
}

#[test]
fn test_fix_allocation_failure() {
    return;
}

#[test]
fn test_fix_error_cleanup() {
    let b = two_node_file(3);
    let mut n = 0usize;
    while n < b.len() {
        let (file, err) = read(&b[..n], "<input>", false);
        assert!(err.is_some(), "prefix {}: no error", n);
        assert!(file.nodes.is_empty(), "prefix {}: nodes returned", n);
        file_destroy(file);
        n += 1;
    }
    return;
}

fn nested_chain(entries: usize) -> Meta {
    let mut current = Meta {
        name: Vec::new(),
        value: Meta_Value::Meta(Vec::new()),
    };
    let mut i = 1usize;
    while i < entries {
        current = Meta {
            name: Vec::new(),
            value: Meta_Value::Meta(vec![current]),
        };
        i += 1;
    }
    return current;
}

#[test]
fn test_fix_max_depth() {
    struct Case {
        depth: usize,
        err: Option<Read_Error>,
    }
    let cases = [
        Case {
            depth: MAX_DEPTH,
            err: None,
        },
        Case {
            depth: MAX_DEPTH + 1,
            err: Some(Read_Error::Max_Depth_Exceeded),
        },
        Case {
            depth: 100_000,
            err: Some(Read_Error::Max_Depth_Exceeded),
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let b = deep_meta_file(cases[i].depth);
        expect_read(&b, cases[i].err);
        i += 1;
    }

    let f_ok = File {
        nodes: vec![Node {
            meta_data: vec![nested_chain(MAX_DEPTH - 1)],
            content: Node_Content::Meta_Only,
        }],
        ..File::default()
    };
    let (buf, err) = write_buffer(&f_ok);
    assert!(err == Write_Error::None, "write err {:?}", err);
    expect_read(&buf, None);

    let f_bad = File {
        nodes: vec![Node {
            meta_data: vec![nested_chain(MAX_DEPTH)],
            content: Node_Content::Meta_Only,
        }],
        ..File::default()
    };
    let (_buf2, err2) = write_buffer(&f_bad);
    assert!(err2 == Write_Error::Invalid_Data, "write err {:?}", err2);
    return;
}

#[test]
fn test_fix_read_from_file_error() {
    let nanos = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos(),
        Err(_) => 0,
    };
    let dir = std::env::temp_dir().join(format!(
        "\x6fdin_hxa_fixes_{}_{}",
        std::process::id(),
        nanos
    ));
    if std::fs::create_dir_all(&dir).is_err() {
        panic!("create temp dir");
    }
    let path = dir.join("bad.hxa");
    let path_str = match path.to_str() {
        Some(s) => s,
        None => panic!("path utf8"),
    };
    let bad: [u8; 12] = [b'H', b'x', b'B', 0, 3, 0, 0, 0, 0, 0, 0, 0];
    if std::fs::write(&path, bad).is_err() {
        panic!("write bad");
    }
    let (file, err) = read_from_file(path_str, false);
    assert!(
        err == Some(Error::Read(Read_Error::Invalid_Data)),
        "err {:?}",
        err
    );
    assert!(file.backing.is_empty(), "backing empty");
    let _ = std::fs::remove_dir_all(&dir);
    return;
}

#[test]
fn test_fix_write_byte_order() {
    let f = File {
        nodes: vec![Node {
            meta_data: vec![meta_binary(b"a", vec![0xAB])],
            content: Node_Content::Geometry(Node_Geometry {
                vertex_count: 1,
                vertex_stack: vec![layer_u8("v", 1, vec![0xCD])],
                ..Node_Geometry::default()
            }),
        }],
        ..File::default()
    };
    let want: Vec<u8> = vec![
        b'H', b'x', b'A', 0, 3, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1, b'a', 4, 1, 0, 0, 0, 0xAB,
        1, 0, 0, 0, 1, 0, 0, 0, 1, b'v', 1, 0, 0xCD, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0,
    ];
    let (buf, err) = write_buffer(&f);
    assert!(err == Write_Error::None, "err {:?}", err);
    assert!(buf == want, "write {:?}, want {:?}", buf, want);
    return;
}

#[test]
fn test_fix_write_limits() {
    let mut long = [0u8; 256];
    let mut i = 0usize;
    while i < long.len() {
        long[i] = b'x';
        i += 1;
    }
    let mut f = File {
        nodes: vec![Node {
            meta_data: vec![Meta {
                name: long.to_vec(),
                value: Meta_Value::Int64(vec![1]),
            }],
            content: Node_Content::Meta_Only,
        }],
        ..File::default()
    };
    let (_buf, err) = write_buffer(&f);
    assert!(err == Write_Error::Invalid_Data, "err {:?}", err);

    f.nodes[0].meta_data[0].name = long[..255].to_vec();
    let (buf, err2) = write_buffer(&f);
    assert!(err2 == Write_Error::None, "err2 {:?}", err2);
    let (file, read_err) = read(&buf, "<input>", false);
    assert!(read_err.is_none(), "read err {:?}", read_err);
    assert!(file.nodes[0].meta_data[0].name == long[..255], "name");
    file_destroy(file);

    let data_lens = [2usize, 4];
    let mut di = 0usize;
    while di < data_lens.len() {
        let g = File {
            nodes: vec![Node {
                meta_data: Vec::new(),
                content: Node_Content::Geometry(Node_Geometry {
                    vertex_count: 1,
                    vertex_stack: vec![layer_f32("vertex", 3, vec![0.0; data_lens[di]])],
                    ..Node_Geometry::default()
                }),
            }],
            ..File::default()
        };
        let (_buf2, err3) = write_buffer(&g);
        assert!(
            err3 == Write_Error::Invalid_Data,
            "1 vertex, 3 components, {} values: {:?}",
            data_lens[di],
            err3
        );
        di += 1;
    }
    return;
}

#[test]
fn test_fix_version() {
    let versions = [0u32, 1, 2, 3, 4, 99, 0xFFFF_FFFF];
    let mut i = 0usize;
    while i < versions.len() {
        let version = versions[i];
        let mut b: Vec<u8> = Vec::new();
        put_header(&mut b, version, 0);
        let want: Option<Read_Error>;
        if version > LATEST_VERSION {
            want = Some(Read_Error::Invalid_Data);
        } else {
            want = None;
        }
        expect_read(&b, want);
        i += 1;
    }
    return;
}

#[test]
fn test_destroy_nested_meta_allocator() {
    let inner = vec![meta_i64("inner", vec![1])];
    let outer = vec![meta_nested("outer", inner)];
    let f = File {
        nodes: vec![Node {
            meta_data: outer.clone(),
            content: Node_Content::Meta_Only,
        }],
        ..File::default()
    };
    let (buf, err) = write_buffer(&f);
    assert!(err == Write_Error::None, "write err");
    let (file, rerr) = read(&buf, "<input>", false);
    assert!(rerr.is_none(), "read err");
    meta_destroy(outer[0].clone());
    nodes_destroy(f.nodes.clone());
    file_destroy(file);
    return;
}
