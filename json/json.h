/* json.h -- JSON implementation. It assumes that the C compiler uses
 * ASCII and input stream uses UTF-8 (if it is not so, you need to convert
 * input encoding to UTF-8 before calling the library or put UTF-8
 * encoder to getcfn callback).
 */

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

#ifndef json_h
#define json_h

#include <limits.h>
#include <stddef.h>
#include <stdio.h>

#define JSON_INIT_OBJ_SIZE 16
#define JSON_INIT_ARR_SIZE 16
#define JSON_INIT_STAB_SIZE 4093

/* Put `[', `{' according to Eric Allman's style. */
#define JSON_PRINT_ALLMAN 0x01
/* Escape ASCII control characters. */
#define JSON_PRINT_ESCCTRL 0x02
/* Escape all non-ascii characters with \u using UTF-16. */
#define JSON_PRINT_ESCNASCII 0x04
/* Escape with upper case hexadecimal digits. Default is lower case. */
#define JSON_PRINT_ESCUPPER 0x08
/* Do not print `:' token. If `indent' is NULL, space(0x20) is printed. */
#define JSON_PRINT_OPTCOLONS 0x10
/* Print `,' at the end of each array list. It's not printed by default. */
#define JSON_PRINT_ARROPTCOMMAS 0x20
/* Print `,' at the end of each key-pair list. It's not printed by default. */
#define JSON_PRINT_OBJOPTCOMMAS 0x40
/* Avoid quote marks as much as possible. They are printed anyway by default.
 */
#define JSON_PRINT_OPTIMIZE_STRS 0x80

/*
 * Do not print `,' in all array lists. They are printed by default.
 * If `indent' is NULL, space(0x20) is printed.
 */
#define JSON_PRINT_ARRNOCOMMAS 0x100
/*
 * Do not print `,' in all key-pair lists. They are printed by default.
 * If `indent' is NULL, space(0x20) is printed.
 */
#define JSON_PRINT_OBJNOCOMMAS 0x200

/* Parser flag: allow C-like multi-line, single-line comments? */
#define JSON_PARSER_COMMENTS 0x001
/* Parser flag: allow optional commas at end of array, object list? */
#define JSON_PARSER_OPTCOMMA 0x002
/*
 * Parser flag: use replacement characters for bad runes.
 * Broken UTF-8 sequence also be synchronized.
 * Default is panic.
 */
#define JSON_PARSER_USEREPCHR 0x004
/*
 * Parser flag: use unknown identifier(not keyword) as string literal.
 * Default is panic.
 */
#define JSON_PARSER_IDENTSTR 0x008

/*
 * Parser flag: single quoted strings are allowed.
 * Default is panic.
 */
#define JSON_PARSER_SQSTRINGS 0x010

/* Parser flag: basical restriction on commas. Optional commas are allowed. */
#define JSON_PARSER_RESTRICTED_COMMAS 0x020

/* Parser flag: all restrictions on commas. No optional commas. */
#define JSON_PARSER_VERY_RESTRICTED_COMMAS 0x040

/* Parser flag: `:' token is optional. It's always required by default. */
#define JSON_PARSER_OPTCOLON 0x080

/*
 * Parser flag: No field unification.
 * Parser unifies fields in all objects by default.
 */
#define JSON_PARSER_OBJNOUNIF 0x100

/*
 * `json_utf8rune' must have at least 32-bits and must be signed integer
 * Actually `json_utf8rune' needs 24 bits to store all Unicode codepoints
 * from 0x000000..0x110000.
 */
#if UINT_MAX >= 4294967295 /* 'int' is at least 32-bit? */
typedef int json_utf8rune;
#else /* 'int' not enough to hold 32 bits? Try 'long' instead. */
typedef long json_utf8rune;
#endif

/* Type for UTF-16 octet. It must be at least 16 bits. */
typedef unsigned short utf8u16;

struct JsonMem;
struct JsonSt;

typedef int (*JsonGetcFn)(struct JsonSt *st);
typedef void (*JsonPutcFn)(struct JsonSt *st, int c);
typedef void *(*JsonMallocFn)(struct JsonMem *mem, size_t n);
typedef void *(*JsonReallocFn)(struct JsonMem *mem, void *p, size_t n);
typedef void (*JsonFreeFn)(struct JsonMem *mem, void *p);

typedef enum JsonError {
  JSON_OK,           /* no error */
  JSON_EBADRUNE,     /* invalid rune */
  JSON_EBIGCOLNO,    /* too big column number */
  JSON_EBIGLINENO,   /* too big line number */
  JSON_ECOLON,       /* expected `:' */
  JSON_EIDENT,       /* unexpected identifier */
  JSON_ELBRAK,       /* expected `[' */
  JSON_EMLCOMEOF,    /* unexpected EOF in multi-line comment */
  JSON_EUNEXPCHAR,   /* unexpected character */
  JSON_ENOMEM,       /* out of memory */
  JSON_ENUMDIGIT,    /* expected decimal digit */
  JSON_ENUMOCTDIGIT, /* expected oct digit after 0 */
  JSON_ENUMXDIGIT,   /* expected hex digit after 0x */
  JSON_EOBJARR,      /* expected `{' or `[' */
  JSON_EEOF,         /* expected end of file */
  JSON_EUNEXPEOF,    /* unexpected end of file */
  JSON_ERBRACE,      /* expected `}' */
  JSON_ERBRAK,       /* expected `]' */
  JSON_ESEMI,        /* expected `,' */
  JSON_ESTR,         /* expected string literal */
  JSON_EUBADC,       /* invalid code point in escape */
  JSON_EUESC2,       /* invalid \\uXXXX\\uXXXX surrogate pair escape */
  JSON_EVAL,         /* expected value */
  JSON_EXDIGIT,      /* expected hex digit after \\x */
  JSON_EEOFINSTR,    /* end of file in string literal */
  JSON_ESNOTTERM,    /* string literal not terminated */
  JSON_EINT,         /* expected integer */
  JSON_EDOTLBRAK,    /* expected `.' or `[' */
  JSON_EBIGNUM,      /* numeric too big */
  JSON_EINDEXTYPE,   /* attempt to index non-array */
  JSON_EBADIDX,      /* index out of bounds */
  JSON_EFIELDTYPE,   /* attempt to get field in non-object */
  JSON_EOBJNOENT,    /* key not found */
  JSON_NERRORS       /* Number of errors. Must be last. */
} JsonError;

typedef enum JsonBool { JSON_FALSE, JSON_TRUE } JsonBool;

struct JsonObject;
struct JsonValue;

typedef struct JsonMem {
  JsonMallocFn mallocfn;
  JsonReallocFn reallocfn;
  JsonFreeFn freefn;
  void *userdata;
} JsonMem;

typedef struct JsonString {
  unsigned char *s; /* NOT null-terminated UTF-8 string */
  size_t len;       /* length of string `s' */
} JsonString;

typedef struct JsonSt {
  JsonGetcFn getcfn;
  JsonPutcFn putcfn;
  void *userdata;
} JsonSt;

typedef struct JsonArray {
  struct JsonValue *vals; /* array of JSON values */
  size_t len;             /* current number of values in array */
  size_t size;            /* array capacity in elements */
} JsonArray;

typedef enum JsonValType {
  JSON_VAL_ARR,  /* array */
  JSON_VAL_BOOL, /* boolean */
  JSON_VAL_NULL, /* null */
  JSON_VAL_INT,  /* integer */
  JSON_VAL_FLT,  /* floating-point */
  JSON_VAL_OBJ,  /* object */
  JSON_VAL_STR   /* string */
} JsonValType;

typedef struct JsonValue {
  JsonValType type;
  union {
    JsonArray *arr;         /* array */
    JsonBool istrue;        /* boolean */
    struct JsonObject *obj; /* object */
    const JsonString *s;    /* number (interger, floating-point), string */
  } u;
} JsonValue;

typedef struct JsonPair {
  const JsonString *key;
  JsonValue val;
} JsonPair;

typedef struct JsonObject { /* XXX: maybe hash table? */
  JsonPair *pairs;          /* array of JSON pairs */
  size_t len;               /* current number of values in array */
  size_t size;              /* array capacity in elements */
} JsonObject;

typedef struct JsonStabEntry {
  JsonString s;               /* NOT null-terminated UTF-8 string */
  struct JsonStabEntry *next; /* next element in single-linked list */
} JsonStabEntry;

typedef struct JsonStab { /* string table */
  JsonStabEntry **tab;    /* hash table */
  size_t size;            /* hash table capacity in elements */
} JsonStab;

typedef struct JsonParser {
  int tokenno;

  /* Line numbers. Type must be unsigned due to overflow checks */
  unsigned long lineno, lexlineno, errlineno;

  /* Column numbers. Type must be unsigned due to overflow checks */
  unsigned long colno, lexcolno, errcolno;

  JsonMem *mem;
  JsonSt *st;
  json_utf8rune peekrune;
  char labytes[10]; /* lookahead bytes to sync invalid UTF-8 sequence. NOT
                       null-terminated! */
  int lenlabytes;
  JsonStab *stab; /* hash table for strings */
  char *lexbuf;   /* lexeme string: NOT null-terminated!!! */
  size_t lenlexbuf, sizelexbuf;
  JsonError errcode;
  unsigned flags;
} JsonParser;

typedef struct JsonSelector {
  char *lexbuf;
  size_t lenlexbuf;
  size_t sizelexbuf;
  JsonMem *mem;
  JsonStab *stab;
  const char *input;
  size_t token_idx;
  JsonError errcode;
} JsonSelector;

void *json_cmalloc(JsonMem *mem, size_t nmemb, size_t size);
JsonArray *json_duparr(const JsonArray *arr, JsonMem *mem);
JsonArray *json_newarray(JsonMem *mem, JsonBool allocate);
JsonObject *json_dupobj(const JsonObject *obj, JsonMem *mem);
JsonObject *json_newobject(JsonMem *mem, JsonBool allocpairs);
JsonPair *json_objectfindpair(JsonObject *obj, const JsonString *key);
JsonValue *json_arraynewval(JsonArray *arr, JsonMem *mem);
JsonValue *json_dupval(const JsonValue *val, JsonMem *mem);
JsonValue *json_dupvalaux(JsonValue *result, const JsonValue *val,
                          JsonMem *mem);
JsonValue *json_newvalue(JsonMem *mem);
JsonValue *json_parse(JsonParser *parser, unsigned flags);
const JsonString *json_stabget(JsonStab *stab, JsonMem *mem, const char *s,
                               size_t slen);
const JsonString *json_stabget_cstr(JsonStab *stab, JsonMem *mem,
                                    const char *s);
int json_stabrm(JsonStab *stab, JsonMem *mem, const char *s, size_t slen);
const char *json_strerror(JsonError err);
int json_addcstrpair(JsonObject *obj, JsonStab *stab, JsonMem *mem,
                     const char *key, const char *val, JsonValType stype,
                     JsonBool unifyfields);
int json_initparser(JsonParser *parser, JsonMem *mem, JsonSt *st,
                    JsonStab *stab);
int json_initselector(JsonSelector *selector, JsonMem *mem, JsonStab *stab,
                      size_t initial_lexbuf);
int json_initstab(JsonStab *stab, JsonMem *mem, size_t size);
int json_objectaddpair(JsonObject *obj, JsonMem *mem, const JsonString *key,
                       const JsonValue *val, JsonBool unifyfields);
int json_objectaddpair_cstr(JsonObject *obj, JsonStab *stab, JsonMem *mem,
                            const char *key, const JsonValue *val,
                            JsonBool unifyfields);
JsonBool json_strisident(const JsonString *s);
int json_pathval(JsonSelector *selector, JsonValue **dst, const JsonValue *root,
                 const char *path);
void json_freearray(JsonArray *arr, JsonMem *mem);
void json_freeobject(JsonObject *obj, JsonMem *mem);
void json_freeparser(JsonParser *parser);
void json_freestab(JsonStab *stab, JsonMem *mem);
void json_freevalue(JsonValue *val, JsonMem *mem);
void json_freevaluedata(JsonValue *val, JsonMem *mem);
int json_obj_rm(JsonObject *obj, const JsonString *key, JsonMem *mem);
int json_arr_rm(JsonArray *arr, size_t idx, JsonMem *mem);
void json_initmem(JsonMem *mem);
void json_print_cstr(JsonSt *stout, const char *s);
void json_print_str(JsonSt *stout, const JsonString *s, unsigned flags);
void json_print_strliteral(JsonSt *stout, const JsonString *s, unsigned flags);
void json_printval(JsonSt *stout, const JsonValue *value, unsigned long level,
                   const char *indent, unsigned flags);
void json_stfopen(JsonSt *st, FILE *fp);
void *json_growvec(JsonMem *mem, void *v, size_t len, size_t *pcap,
                   size_t typesize, size_t nelemadd);

#define json_getc(st) ((st)->getcfn(st))
#define json_putc(st, c) ((st)->putcfn((st), (c)))
#define json_malloc(mem, n) ((mem)->mallocfn((mem), (n)))
#define json_realloc(mem, p, n) ((mem)->reallocfn((mem), (p), (n)))
#define json_free(mem, p) ((mem)->freefn((mem), (p)))

/*
 * NOTE: `a', `b' must point to strings in the same `stab' for correct
 * comparation!
 * Since all string literals are unified in `stab' we can use
 * pointer equality for string equality.
 */
#define json_eqstr(a, b) ((a) == (b))

#endif
