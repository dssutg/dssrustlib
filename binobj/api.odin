package binobj

import "base:runtime"
import "core:mem"
import "core:reflect"

// marshal encodes value into a self-contained buffer: a header followed by
// exactly one message, which itself carries every type description the value
// needs. The returned slice is allocated with the given allocator and the caller
// owns it; `mem` has no reflection-based destructor, so release it yourself.
//
// The type table and the message scratch space are `context.temp_allocator`
// scratch: they are freed when `marshal` returns and never escape.
marshal :: proc(value: $T, allocator := context.allocator) -> ([]u8, Error) {
	return marshal_with_options(value, default_options(), allocator)
}

// marshal_with_options is `marshal` with explicit options. This compiler
// requires a default parameter to be a constant, so the option-taking variant is
// a separate proc rather than a defaulted argument, matching `diamond_square`'s
// `generate` / `generate_with_config` split.
marshal_with_options :: proc(
	value: $T,
	options: Options,
	allocator := context.allocator,
) -> (
	[]u8,
	Error,
) {
	w := writer_init(allocator)
	defer destroy_writer(&w)

	put_raw(&w, as_raw_bytes(MAGIC))
	put_uvarint(&w, FORMAT_VERSION)

	table := table_init(context.temp_allocator)
	defer table_destroy(&table)

	// The value is written into a scratch buffer first so that every type it
	// needs is registered by the time the descriptor table is written. Encoding
	// registers types as it walks the value, so a value whose static type only
	// reaches other types indirectly still gets them described.
	scratch := writer_init(context.temp_allocator)
	defer destroy_writer(&scratch)

	info := reflect.type_info_base(type_info_of(T))
	id, err := register(&table, info)
	if err != nil {
		return nil, err
	}
	// `encode_value` only reads through this pointer, but a procedure parameter
	// is not addressable, so the value is copied to make a destination for it.
	payload := value
	if encode_err := encode_value(&scratch, &table, id, info, rawptr(&payload), options);
	   encode_err != nil {
		return nil, encode_err
	}

	write_table(&w, &table, 0)
	put_uvarint(&w, u64(id))
	put_raw(&w, scratch.data[:])

	return take_data(&w), nil
}

// unmarshal decodes a buffer produced by `marshal` into dst, whose type the
// caller states at the call site:
//
//	var player: Player
//	err := binobj.unmarshal(data, &player)
//
// The destination is passed as a pointer rather than inferred from a polymorphic
// return, matching `core:encoding/json`'s `unmarshal`.
//
// The decoded strings, slices, dynamic arrays and byte runs are allocated with
// the given allocator, and the caller owns the whole tree. A transmitted type
// that cannot be represented by the destination is reported rather than
// truncated, and a transmitted struct field with no counterpart is reported
// unless `Options.skip_unknown_fields` is set.
unmarshal :: proc(data: []u8, dst: ^$T, allocator := context.allocator) -> Error {
	return unmarshal_with_options(data, dst, default_options(), allocator)
}

// unmarshal_with_options is `unmarshal` with explicit options.
unmarshal_with_options :: proc(
	data: []u8,
	dst: ^$T,
	options: Options,
	allocator := context.allocator,
) -> Error {
	d := decoder_init(data, allocator, options)
	defer decoder_destroy(&d)
	return decode(&d, dst)
}

// unmarshal_value decodes a buffer into a `Value`, a tree shaped by the stream's
// own type descriptions. Use it when the schema is not known in advance, or when
// the value must be released again: `destroy_value` frees the whole tree.
//
//	stream, err := binobj.unmarshal_value(data)
//	defer binobj.destroy_value(&stream, allocator)
unmarshal_value :: proc(data: []u8, allocator := context.allocator) -> (value: Value, err: Error) {
	return unmarshal_value_with_options(data, default_options(), allocator)
}

// unmarshal_value_with_options is `unmarshal_value` with explicit options.
unmarshal_value_with_options :: proc(
	data: []u8,
	options: Options,
	allocator := context.allocator,
) -> (
	value: Value,
	err: Error,
) {
	d := decoder_init(data, allocator, options)
	defer decoder_destroy(&d)
	return decode_next(&d)
}

// Decoder reads messages from a buffer. Successive calls consume successive
// messages, so one stream may hold many values, and the type table grows across
// them: a type sent once is not sent again.
Decoder :: struct {
	// reader is the cursor over the buffer.
	reader:      Reader,
	// table holds the type descriptions seen so far, across all messages.
	table:       Type_Table,
	// options control struct field matching and trailing data.
	options:     Options,
	// allocator owns everything the decoded values allocate.
	allocator:   mem.Allocator,
	// offset is where the current message's new descriptors began.
	offset:      int,
	// header_read records whether the stream header has been consumed.
	header_read: bool,
	// rollback records every block a decode has placed in its destination. A
	// failed decode cannot hand those blocks to the caller -- the destination is
	// only partially written -- so they are released here instead. On success
	// the list is dropped without freeing: the caller owns the destination.
	rollback:    [dynamic]Alloc_Record,
}

// Alloc_Record is one block a decode produced. `size` is the exact size the
// block was requested with, which a `Tracking_Allocator` needs to match its
// bookkeeping on free.
Alloc_Record :: struct {
	block:     rawptr,
	size:      int,
	allocator: mem.Allocator,
}

// record_alloc adds a block the decode produced to the decoder's rollback list.
@(private)
record_alloc :: proc(d: ^Decoder, block: rawptr, size: int) {
	record_list_alloc(&d.rollback, d.allocator, block, size)
}

// record_list_alloc is the signature-agnostic form of `record_alloc`, used where
// a store proc receives the rollback list (and its allocator) directly rather
// than the whole decoder. Nil blocks never happen on allocation, but guarding
// them keeps the trivial or malformed cases from registering a free of nothing.
@(private)
record_list_alloc :: proc(
	list: ^[dynamic]Alloc_Record,
	allocator: mem.Allocator,
	block: rawptr,
	size: int,
) {
	if block == nil {
		return
	}
	append(list, Alloc_Record{block = block, size = size, allocator = allocator})
}

// clear_rollback drops the rollback list without freeing anything. It is called
// at the start of a message, when the previous message's blocks, if any, were
// handed to the caller.
@(private)
clear_rollback :: proc(d: ^Decoder) {
	clear(&d.rollback)
}

// release_rollback frees every block the current message's decode produced, for
// the case where the decode failed and the destination is only partially
// written. After this the `Value` tree or concrete destination it was building
// is garbage and must not be read or released again.
@(private)
release_rollback :: proc(d: ^Decoder) {
	for record in d.rollback {
		// Sized on purpose: a sized allocator can reclaim a block without a
		// second lookup, and a `Tracking_Allocator` counts exactly this.
		runtime.mem_free_with_size(record.block, record.size, record.allocator)
	}
	clear(&d.rollback)
}

// decoder_init returns a Decoder positioned at the start of data. data is
// borrowed: it must outlive the Decoder.
decoder_init :: proc(data: []u8, allocator: mem.Allocator, options: Options) -> Decoder {
	return Decoder {
		reader = reader_init(data, allocator),
		table = table_init(allocator),
		options = options,
		allocator = allocator,
		rollback = make([dynamic]Alloc_Record, 0, 16, allocator),
	}
}

// decoder_destroy releases the descriptor table the Decoder built. The rollback
// list is cleared without freeing: the blocks it records belong to whoever
// decoded the last message, and a failed message freed them at the point of
// failure.
decoder_destroy :: proc(d: ^Decoder) {
	table_destroy(&d.table)
	clear(&d.rollback)
	delete(d.rollback)
}

// read_header consumes the stream header, once.
@(private)
read_header :: proc(d: ^Decoder) -> Error {
	if d.header_read {
		return nil
	}
	magic, raw_err := read_raw(&d.reader, len(MAGIC))
	if raw_err != nil {
		return raw_err
	}
	if !bytes_equal(magic, as_raw_bytes(MAGIC)) {
		return Bad_Magic_Error.Bad_Magic
	}
	version, version_err := read_uvarint(&d.reader)
	if version_err != nil {
		return version_err
	}
	if version != FORMAT_VERSION {
		return Bad_Version_Error{found = version}
	}
	d.header_read = true
	return nil
}

// decode reads the next message into dst, whose type the caller states at the
// call site:
//
//	var player: Player
//	err := binobj.decode(d, &player)
decode :: proc(d: ^Decoder, dst: ^$T) -> Error {
	clear_rollback(d)
	id, err := read_message(d)
	if err != nil {
		return err
	}
	info := reflect.type_info_base(type_info_of(T))
	err = decode_value(d, id, info, rawptr(dst), d.allocator)
	if err != nil {
		release_rollback(d)
	}
	return err
}

// decode_next reads the next message into a `Value`.
decode_next :: proc(d: ^Decoder) -> (value: Value, err: Error) {
	clear_rollback(d)
	id, message_err := read_message(d)
	if message_err != nil {
		return Nil_Value{}, message_err
	}
	value, err = read_value(d, id, d.allocator)
	if err != nil {
		release_rollback(d)
		return Nil_Value{}, err
	}
	return value, nil
}

// read_message consumes the header if it has not been read, then the message's
// new type descriptions, then the root type id. Splitting this out is what makes
// `decode` and `decode_next` differ only in what they do with the id.
@(private)
read_message :: proc(d: ^Decoder) -> (id: int, err: Error) {
	if header_err := read_header(d); header_err != nil {
		return 0, header_err
	}
	offset, table_err := read_table(&d.reader, &d.table, d.options)
	if table_err != nil {
		return 0, table_err
	}
	d.offset = offset
	return read_id(&d.reader)
}

// at_end reports whether the whole buffer has been consumed.
at_end :: proc(d: ^Decoder) -> bool {
	return eof(&d.reader)
}

// table_destroy releases the type table's allocations.
@(private)
table_destroy :: proc(t: ^Type_Table) {
	destroy(t)
}

// Encoder writes messages into a growing buffer, keeping one type table across
// all of them, so a stream of values that share types sends each type's
// description exactly once.
//
//	e := binobj.encoder_init(allocator)
//	defer destroy(binobj, &e)
//	binobj.encode(&e, first)
//	binobj.encode(&e, second)
//	stream := binobj.take_data(&e)
Encoder :: struct {
	// table accumulates descriptions across messages.
	table:   Type_Table,
	// buffer is the finished stream, including the header.
	buffer:  Writer,
	// scratch is the current message's value, rewritten per message.
	scratch: Writer,
	// sent is how many descriptions have already been written, i.e. where the
	// next message's new descriptions begin.
	sent:    int,
	// options control zero-field skipping.
	options: Options,
}

// encoder_init returns an Encoder with the stream header already written.
encoder_init :: proc(allocator: mem.Allocator) -> Encoder {
	return encoder_init_with_options(allocator, default_options())
}

// encoder_init_with_options is `encoder_init` with explicit options.
encoder_init_with_options :: proc(allocator: mem.Allocator, options: Options) -> Encoder {
	buffer := writer_init(allocator)
	put_raw(&buffer, as_raw_bytes(MAGIC))
	put_uvarint(&buffer, FORMAT_VERSION)
	return Encoder {
		table = table_init(allocator),
		buffer = buffer,
		scratch = writer_init(allocator),
		options = options,
	}
}

// encode appends one message holding value.
encode :: proc(e: ^Encoder, value: $T) -> Error {
	// Each message starts from an empty scratch buffer, but the type table is
	// kept, so a type the previous message already described is not resent.
	destroy_writer(&e.scratch)
	e.scratch = writer_init(e.buffer.allocator)

	info := reflect.type_info_base(type_info_of(T))
	id, err := register(&e.table, info)
	if err != nil {
		return err
	}
	payload := value
	if encode_err := encode_value(&e.scratch, &e.table, id, info, rawptr(&payload), e.options);
	   encode_err != nil {
		return encode_err
	}

	write_table(&e.buffer, &e.table, e.sent)
	e.sent = count(&e.table)
	put_uvarint(&e.buffer, u64(id))
	put_raw(&e.buffer, e.scratch.data[:])
	return nil
}

// take_stream hands the finished stream to the caller and resets the Encoder.
take_stream :: proc(e: ^Encoder) -> []u8 {
	data := take_data(&e.buffer)
	// The header has already been consumed, so a reused Encoder must not write
	// it again.
	put_raw(&e.buffer, as_raw_bytes(MAGIC))
	put_uvarint(&e.buffer, FORMAT_VERSION)
	return data
}

// destroy_encoder releases the Encoder's buffers and type table.
destroy_encoder :: proc(e: ^Encoder) {
	destroy_writer(&e.buffer)
	destroy_writer(&e.scratch)
	table_destroy(&e.table)
}

// read_value decodes a value described by wire type id into a `Value`, with no
// destination type to satisfy. This is the path that can represent a map, since
// a map is built as a list of entries rather than as an Odin map.
@(private)
read_value :: proc(d: ^Decoder, id: int, allocator: mem.Allocator) -> (value: Value, err: Error) {
	description, desc_err := get(&d.table, id)
	if desc_err != nil {
		return Nil_Value{}, desc_err
	}
	element_id := description.elem
	element_info := d.table.infos[element_id]

	#partial switch description.kind {
	case .Bool:
		flag, read_err := read_bool(&d.reader)
		if read_err != nil {
			return Nil_Value{}, read_err
		}
		return Bool_Value(flag), nil

	case .Int, .Enum, .Bit_Set:
		raw, read_err := read_integer_bits(d, description)
		if read_err != nil {
			return Nil_Value{}, read_err
		}
		// A value with no declared sign is reported as unsigned. Which of the
		// three kinds produced it is not on the wire.
		if description.signed {
			return Int_Value(i64(raw)), nil
		}
		return Uint_Value(u64(raw)), nil

	case .Float:
		bits, read_err := read_bits(&d.reader, description.size_bits / 8)
		if read_err != nil {
			return Nil_Value{}, read_err
		}
		return float_value(bits, description.size_bits, allocator), nil

	case .Complex:
		width := description.size_bits / 8
		real, real_err := read_bits(&d.reader, width)
		if real_err != nil {
			return Nil_Value{}, real_err
		}
		imaginary, imag_err := read_bits(&d.reader, width)
		if imag_err != nil {
			return Nil_Value{}, imag_err
		}
		real_part := float_bits(f64(0), real, width, allocator)
		imag_part := float_bits(f64(0), imaginary, width, allocator)
		return Complex_Value(complex128(real_part) + complex128(imag_part) * 1i), nil

	case .Quaternion:
		width := description.size_bits / 8
		real, real_err := read_bits(&d.reader, width)
		if real_err != nil {
			return Nil_Value{}, real_err
		}
		imaginary, imag_err := read_bits(&d.reader, width)
		if imag_err != nil {
			return Nil_Value{}, imag_err
		}
		half := 0.5
		real_part := float_bits(f64(0), real, width, allocator)
		imag_part := float_bits(f64(0), imaginary, width, allocator)
		return Quat_Value(quaternion(w = real_part, x = imag_part * half, y = 0, z = 0)), nil

	case .String:
		length, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return Nil_Value{}, count_err
		}
		bytes, raw_err := read_raw(&d.reader, length)
		if raw_err != nil {
			return Nil_Value{}, raw_err
		}
		text := clone_string(allocator, string(bytes))
		record_alloc(d, string_data(text), len(text))
		return String_Value(text), nil

	case .Bytes:
		length, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return Nil_Value{}, count_err
		}
		bytes, raw_err := read_raw(&d.reader, length)
		if raw_err != nil {
			return Nil_Value{}, raw_err
		}
		blob := clone_bytes(allocator, bytes)
		record_alloc(d, raw_data(blob), len(blob))
		return Bytes_Value(blob), nil

	case .Array:
		// Sized exactly, because a `Value` list is released through
		// `runtime.delete_slice`, which frees `len` elements: a list whose
		// capacity exceeded its length could only be released by its length.
		items := make([]Value, description.count, allocator)
		record_alloc(d, raw_data(items), description.count * size_of(Value))
		filled := 0
		for _ in 0 ..< description.count {
			item, item_err := read_value(d, element_id, allocator)
			if item_err != nil {
				return Nil_Value{}, item_err
			}
			items[filled] = item
			filled += 1
		}
		// The list is handed to the union by assignment rather than by literal:
		// this compiler mis-sets the tag of a union initialized from a literal.
		boxed: Value = items
		return boxed, nil

	case .Slice, .Dynamic_Array, .Fixed_Capacity_Dynamic_Array:
		count, count_err := read_count(&d.reader, 1)
		if count_err != nil {
			return Nil_Value{}, count_err
		}
		items := make([]Value, count, allocator)
		record_alloc(d, raw_data(items), count * size_of(Value))
		filled := 0
		for _ in 0 ..< count {
			item, item_err := read_value(d, element_id, allocator)
			if item_err != nil {
				return Nil_Value{}, item_err
			}
			items[filled] = item
			filled += 1
		}
		boxed: Value = items
		return boxed, nil

	case .Map:
		return read_map(d, description, allocator)

	case .Struct:
		return read_struct(d, description, allocator)

	case .Pointer:
		present, read_err := read_bool(&d.reader)
		if read_err != nil {
			return Nil_Value{}, read_err
		}
		if !present {
			return Nil_Value{}, nil
		}
		inner, inner_err := read_value(d, element_id, allocator)
		if inner_err != nil {
			return Nil_Value{}, inner_err
		}
		// A pointer is a box, so it owns its own copy of the pointed-at value
		// and `destroy_value` can free it independently.
		box, alloc_err := mem.new(Value, allocator)
		if alloc_err != nil {
			return Nil_Value{}, alloc_err
		}
		record_alloc(d, box, size_of(Value))
		box^ = inner
		boxed: Value = box
		return boxed, nil

	case .Variant:
		return read_variant(d, description, allocator)

	case .Invalid:
		return Nil_Value{}, Invalid_Format_Error.Invalid_Format
	}
	return Nil_Value{}, Invalid_Format_Error.Invalid_Format
}

// read_integer_bits reads an integer of a description's width, sign extending
// when the description says it is signed.
@(private)
read_integer_bits :: proc(d: ^Decoder, description: ^Wire_Type) -> (value: u128, err: Error) {
	n := (description.size_bits + 7) / 8
	if n > 8 {
		high, high_err := read_uvarint(&d.reader)
		if high_err != nil {
			return 0, high_err
		}
		low, low_err := read_uvarint(&d.reader)
		if low_err != nil {
			return 0, low_err
		}
		return u128(high) << 64 | u128(low), nil
	}
	if description.signed {
		signed, read_err := read_svarint(&d.reader)
		if read_err != nil {
			return 0, read_err
		}
		return u128(signed), nil
	}
	unsigned, read_err := read_uvarint(&d.reader)
	if read_err != nil {
		return 0, read_err
	}
	return u128(unsigned), nil
}

// float_value widens a decoded float of any supported width to an f64, which is
// what a `Value` reports. An f16 is widened through f32, so a half precision
// value survives a round trip without loss.
@(private)
float_value :: proc(bits: u128, size_bits: int, allocator: mem.Allocator) -> Float_Value {
	switch size_bits {
	case 16:
		return Float_Value(f32(f16(transmute(u16)u16(bits))))
	case 32:
		return Float_Value(f64(transmute(f32)u32(bits)))
	case 64:
		return Float_Value(transmute(f64)u64(bits))
	}
	return Float_Value(0)
}

// float_bits is the raw-bit counterpart of `float_value`, kept beside it so the
// two directions of the same conversion cannot drift apart.
@(private)
float_bits :: proc(zero: f64, bits: u128, size_bits: int, allocator: mem.Allocator) -> f64 {
	switch size_bits {
	case 16:
		return f64(f32(f16(transmute(u16)u16(bits))))
	case 32:
		return f64(transmute(f32)u32(bits))
	case 64:
		return transmute(f64)u64(bits)
	}
	return zero
}

// read_map reads a map as a list of entries. Map order is unspecified, so the
// entries are not sorted and `value_equal` matches them by key.
@(private)
read_map :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	allocator: mem.Allocator,
) -> (
	value: Value,
	err: Error,
) {
	entries, count_err := read_count(&d.reader, 1)
	if count_err != nil {
		return Nil_Value{}, count_err
	}
	// Sized exactly: the rollback list frees the block by `size_of(Map_Entry) *
	// entries`, and one assignment per slot means the array never reallocates.
	list := make([dynamic]Map_Entry, entries, entries, allocator)
	record_alloc(d, raw_data(list), entries * size_of(Map_Entry))
	for index in 0 ..< entries {
		key, key_err := read_string_value(d, allocator)
		if key_err != nil {
			return Nil_Value{}, key_err
		}
		entry, entry_err := read_value(d, description.val, allocator)
		if entry_err != nil {
			return Nil_Value{}, entry_err
		}
		list[index] = Map_Entry {
			key   = key,
			value = entry,
		}
	}
	// The union's map variant is the dynamic array itself, not a slice over it.
	boxed: Value = list
	return boxed, nil
}

// read_string_value reads a string without a known type, used for map keys. A
// key of any other kind is rendered as its `value_to_string` form, which keeps
// the map representable rather than rejecting a legal `map[int]T`.
@(private)
read_string_value :: proc(d: ^Decoder, allocator: mem.Allocator) -> (value: string, err: Error) {
	length, count_err := read_count(&d.reader, 1)
	if count_err != nil {
		return "", count_err
	}
	bytes, raw_err := read_raw(&d.reader, length)
	if raw_err != nil {
		return "", raw_err
	}
	text := clone_string(allocator, string(bytes))
	record_alloc(d, string_data(text), len(text))
	return text, nil
}

// read_struct reads a struct into a `Struct_Value`, preserving the transmitted
// field order and omitting the fields the encoder skipped.
@(private)
read_struct :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	allocator: mem.Allocator,
) -> (
	value: Value,
	err: Error,
) {
	transmitted, count_err := read_count(&d.reader, 1)
	if count_err != nil {
		return Nil_Value{}, count_err
	}
	// Both lists are sized exactly: the rollback list frees each block by its
	// length, so a block whose capacity exceeded its length could not be
	// released, and nothing here grows after the fill.
	names := make([]string, transmitted, allocator)
	values := make([]Value, transmitted, allocator)
	record_alloc(d, raw_data(names), transmitted * size_of(string))
	record_alloc(d, raw_data(values), transmitted * size_of(Value))
	filled := 0
	previous := -1
	for _ in 0 ..< transmitted {
		delta, delta_err := read_count(&d.reader, 1)
		if delta_err != nil {
			return Nil_Value{}, delta_err
		}
		if delta < 1 {
			return Nil_Value{}, Invalid_Format_Error.Invalid_Format
		}
		previous += delta
		if previous >= len(description.fields) {
			return Nil_Value{}, Invalid_Format_Error.Invalid_Format
		}
		name := clone_string(allocator, description.fields[previous].name)
		record_alloc(d, string_data(name), len(name))
		names[filled] = name
		field, field_err := read_value(d, description.fields[previous].type, allocator)
		if field_err != nil {
			return Nil_Value{}, field_err
		}
		values[filled] = field
		filled += 1
	}
	// Built into a local first: this compiler mis-sets the union tag when a
	// struct variant is initialized from a literal that contains a non-empty
	// slice literal, which is exactly the shape built above.
	tmp := Struct_Value {
		names  = names,
		values = values,
	}
	return tmp, nil
}

// read_variant reads a union into a `Variant_Value`, which keeps the active
// variant's index so a caller can see which variant was transmitted even
// without the Odin union's own declaration order.
@(private)
read_variant :: proc(
	d: ^Decoder,
	description: ^Wire_Type,
	allocator: mem.Allocator,
) -> (
	value: Value,
	err: Error,
) {
	is_nil, nil_err := read_bool(&d.reader)
	if nil_err != nil {
		return Nil_Value{}, nil_err
	}
	if is_nil {
		empty := Variant_Value {
			index  = -1,
			value  = nil,
			is_nil = true,
		}
		return empty, nil
	}
	index, index_err := read_count(&d.reader, 1)
	if index_err != nil {
		return Nil_Value{}, index_err
	}
	if index >= description.count {
		return Nil_Value{}, Invalid_Format_Error.Invalid_Format
	}
	inner, inner_err := read_value(d, description.variants[index], allocator)
	if inner_err != nil {
		return Nil_Value{}, inner_err
	}
	// The value is boxed rather than referenced: taking the address of the local
	// would put the box in compiler storage, and `destroy_value` frees it with
	// the decode's allocator, which only `mem.new` matches.
	box, alloc_err := mem.new(Value, allocator)
	if alloc_err != nil {
		return Nil_Value{}, alloc_err
	}
	record_alloc(d, box, size_of(Value))
	box^ = inner
	boxed := Variant_Value {
		index  = index,
		value  = box,
		is_nil = false,
	}
	return boxed, nil
}
