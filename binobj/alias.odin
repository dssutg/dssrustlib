package binobj

import "base:runtime"

// This package matches on Odin's runtime reflection records. They live in
// `base:runtime` and carry long names, so they are aliased here once rather
// than qualified at every use site. An alias is exactly the same type, so a
// type assertion against one of these is a match against the runtime's own
// union variant.
Type_Info :: runtime.Type_Info

Type_Info_Boolean :: runtime.Type_Info_Boolean
Type_Info_Integer :: runtime.Type_Info_Integer
Type_Info_Rune :: runtime.Type_Info_Rune
Type_Info_Float :: runtime.Type_Info_Float
Type_Info_Complex :: runtime.Type_Info_Complex
Type_Info_Quaternion :: runtime.Type_Info_Quaternion
Type_Info_String :: runtime.Type_Info_String
Type_Info_Pointer :: runtime.Type_Info_Pointer
Type_Info_Array :: runtime.Type_Info_Array
Type_Info_Slice :: runtime.Type_Info_Slice
Type_Info_Dynamic_Array :: runtime.Type_Info_Dynamic_Array
Type_Info_Fixed_Capacity_Dynamic_Array :: runtime.Type_Info_Fixed_Capacity_Dynamic_Array
Type_Info_Simd_Vector :: runtime.Type_Info_Simd_Vector
Type_Info_Matrix :: runtime.Type_Info_Matrix
Type_Info_Struct :: runtime.Type_Info_Struct
Type_Info_Union :: runtime.Type_Info_Union
Type_Info_Enum :: runtime.Type_Info_Enum
Type_Info_Map :: runtime.Type_Info_Map
Type_Info_Bit_Set :: runtime.Type_Info_Bit_Set
Type_Info_Soa_Pointer :: runtime.Type_Info_Soa_Pointer

// Raw_Map is the header of an Odin map, which is all the runtime exposes to a
// reflective reader.
Raw_Map :: runtime.Raw_Map
