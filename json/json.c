/* json.c -- JSON implementation. It assumes that the C compiler uses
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

#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "json.h"

/* Maximum Unicode codepoint. */
#define UTF8_UNICODE_MAX 0x10FFFF

/* Low and high surrogates. */
#define UTF8_LOW_SURROGATE 0xD800
#define UTF8_HIGH_SURROGATE 0xDFFF

/* Unicode replacement character. */
#define UTF8_REPLACEMENT_RUNE 0xFFFD

/* Invalid rune code. */
#define UTF8_BADRUNE ((json_utf8rune) - 1)

/* EOF rune code. */
#define UTF8_EOFRUNE ((json_utf8rune) - 2)

/* Buffer size in bytes to keep any rune in UTF-8 sequence plus null byte. */
#define UTF8_NCHBUF 5

/* Buffer size in 'utf8u16' to keep any rune in UTF-16 sequence. */
#define UTF8_NCHBUF16 2

/* Buffer size in runes for function. */
#define NLEXBUF_INITIAL 1024

#define UNUSED(x) ((void)(x))

/* List of complex tokens. */
enum {
  TK_EOF = 128,
  TK_TRUE,
  TK_FALSE,
  TK_NULL,
  TK_INT,
  TK_FLT,
  TK_STR,
  TK_UNICODE
};

static JsonArray *parse_array(JsonParser *parser);
static JsonObject *parse_object(JsonParser *parser);
static void printval(JsonSt *stout, const JsonValue *value, unsigned long level,
                     const char *indent, unsigned flags);

/* =============================================================================
 * Error manager
 * ============================================================================{
 */

const char *json_strerror(JsonError err) {
  static const char *errors[] = {
      "no error",                                     /* JSON_OK */
      "invalid rune",                                 /* JSON_EBADRUNE */
      "too big column number",                        /* JSON_EBIGCOLNO */
      "too big line number",                          /* JSON_EBIGLINENO */
      "expected `:'",                                 /* JSON_ECOLON */
      "unexpected identifier",                        /* JSON_EIDENT */
      "expected `['",                                 /* JSON_ELBRAK */
      "unexpected EOF in multi-line comment",         /* JSON_EMLCOMEOF */
      "unexpected character",                         /* JSON_EUNEXPCHAR */
      "out of memory",                                /* JSON_ENOMEM */
      "expected decimal digit",                       /* JSON_ENUMDIGIT */
      "expected oct digit after 0",                   /* JSON_ENUMOCTDIGIT */
      "expected hex digit after 0x",                  /* JSON_ENUMXDIGIT */
      "expected `{' or `['",                          /* JSON_EOBJARR */
      "expected end of file",                         /* JSON_EEOF */
      "unexpected end of file",                       /* JSON_EUNEXPEOF */
      "expected `}'",                                 /* JSON_ERBRACE */
      "expected `]'",                                 /* JSON_ERBRAK */
      "expected `,'",                                 /* JSON_ESEMI */
      "expected string literal",                      /* JSON_ESTR */
      "invalid code point in escape",                 /* JSON_EUBADC */
      "invalid \\uXXXX\\uXXXX surrogate pair escape", /* JSON_EUESC2 */
      "expected value",                               /* JSON_EVAL */
      "expected hex digit after \\x",                 /* JSON_EXDIGIT */
      "end of file in string literal",                /* JSON_EEOFINSTR */
      "string literal not terminated",                /* JSON_ESNOTTERM */
      "expected integer",                             /* JSON_EINT */
      "expected `.' or `['",                          /* JSON_EDOTLBRAK */
      "numeric too big",                              /* JSON_EBIGNUM */
      "attempt to index non-array",                   /* JSON_EINDEXTYPE */
      "index out of bounds",                          /* JSON_EBADIDX */
      "attempt to get field in non-object",           /* JSON_EFIELDTYPE */
      "key not found"                                 /* JSON_EOBJNOENT */
  };
  if (err < 0 || err >= JSON_NERRORS)
    return "unknown error";
  return errors[(size_t)err];
}

static void errorat(JsonParser *parser, JsonError err, JsonBool lexstart) {
  if (lexstart) {
    parser->errlineno = parser->lexlineno;
    parser->errcolno = parser->lexcolno;
  } else {
    parser->errlineno = parser->lineno;
    parser->errcolno = parser->colno;
  }

  if (parser->errlineno == 0)
    parser->errlineno = 1;
  if (parser->errcolno == 0)
    parser->errcolno = 1;

  parser->errcode = err;
}

/*
 * }============================================================================
 * Unicode class analyzer
 * ============================================================================{
 */

static int rune_isspace(json_utf8rune c) {
  switch (c) {
  case 0x0009: /* character tabulation: \t */
  case 0x000A: /* line feed: \n */
  case 0x000B: /* line tabulation: \v */
  case 0x000C: /* form feed: \f */
  case 0x000D: /* carriage return: \r */
  case 0x0020: /* space */
  case 0x0085: /* next line */
  case 0x00A0: /* no-break space */
  case 0x1680: /* ogham space mark */
  case 0x2000: /* en quad */
  case 0x2001: /* em quad */
  case 0x2002: /* en space */
  case 0x2003: /* em space */
  case 0x2004: /* three-per-em space */
  case 0x2005: /* four-per-em space */
  case 0x2006: /* six-per-em space */
  case 0x2007: /* figure space */
  case 0x2008: /* punctuation space */
  case 0x2009: /* thin space */
  case 0x200A: /* hair space */
  case 0x2028: /* line separator */
  case 0x2029: /* paragraph separator */
  case 0x202F: /* narrow no-break space */
  case 0x205F: /* medium mathematical space */
  case 0x3000: /* ideographic space */
  case 0x180E: /* mongolian vowel separator */
  case 0x200B: /* zero width space */
  case 0x200C: /* zero width non-joiner */
  case 0x200D: /* zero width joiner */
  case 0x2060: /* word joiner */
  case 0xFEFF: /* zero width non-breaking space */
    return 1;
  default:
    return 0;
  }
}

static int rune_isnewline(json_utf8rune c) {
  switch (c) {
  case 0x000A: /* LF: Line Feed */
  case 0x000B: /* VT: Vertical Tab */
  case 0x000C: /* FF: Form Feed */
  case 0x000D: /* CR: Carriage Return */
  case 0x0085: /* NEL: Next Line */
  case 0x2028: /* LS: Line Separator */
  case 0x2029: /* PS: Paragraph Separator */
    return 1;
  default:
    return 0;
  }
}

static int ascii_islalnum(json_utf8rune c) {
  return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
         (c >= '0' && c <= '9') || c == '_';
}

static int ascii_islalpha(json_utf8rune c) {
  return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_';
}

static int ascii_isdigit(json_utf8rune c) { return c >= '0' && c <= '9'; }

static int rune_xdigit2ival(json_utf8rune c) {
  if (c >= '0' && c <= '9')
    return c - '0';
  if (c >= 'A' && c <= 'F')
    return c - 'A' + 10;
  if (c >= 'a' && c <= 'f')
    return c - 'a' + 10;
  return -1;
}

static int rune_octdigit2ival(json_utf8rune c) {
  if (c >= '0' && c <= '7')
    return c - '0';
  return -1;
}

static int ascii_isctrl(int c) {
  assert(c >= 0);
  return c < 32 || c == 127;
}

/*
 * }============================================================================
 * UTF-8 Stream Reader
 * ============================================================================{
 */

static int utf8clen1(int c) {
  if (c < 0x80) /* 0xxxxxxx */
    return 1;
  if ((c & 0xe0) == 0xc0) /* 110XXXXx 10xxxxxx */
    return 2;
  if ((c & 0xf0) == 0xe0) /* 1110XXXX 10Xxxxxx 10xxxxxx */
    return 3;
  if ((c & 0xf8) == 0xf0) /*11110XXX 10XXxxxx 10xxxxxx 10xxxxxx*/
    return 4;
  return 0;
}

static int utf8issurrogate(json_utf8rune c) {
  return (c >= UTF8_LOW_SURROGATE && c <= UTF8_HIGH_SURROGATE);
}

static int utf8validrune(json_utf8rune c) {
  return c >= 0 &&                     /* Non-negative and */
         !utf8issurrogate(c) &&        /* not surrogate and */
         c != 0xFFFE && c != 0xFFFF && /* not non-character and */
         c <= UTF8_UNICODE_MAX;        /* not too big codepoint? */
}

static int utf8fromrune(char buf[UTF8_NCHBUF], json_utf8rune c) {
  assert(buf != NULL);

  if (!utf8validrune(c))
    return 0;

  if (c < 0x80) { /* ascii? (0xxxxxxx) */
    buf[0] = c;
    buf[1] = '\0';
    return 1;
  } else if (c < 0x800) { /* 110xxxxx 10xxxxxx */
    buf[0] = ((c >> 6) & 0x1F) | 0xC0;
    buf[1] = ((c >> 0) & 0x3F) | 0x80;
    buf[2] = '\0';
    return 2;
  } else if (c < 0x10000) { /* 1110xxxx 10xxxxxx 10xxxxxx */
    buf[0] = ((c >> 12) & 0x0F) | 0xE0;
    buf[1] = ((c >> 6) & 0x3F) | 0x80;
    buf[2] = ((c >> 0) & 0x3F) | 0x80;
    buf[3] = '\0';
    return 3;
  } else { /* 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx */
    buf[0] = ((c >> 18) & 0x07) | 0xF0;
    buf[1] = ((c >> 12) & 0x3F) | 0x80;
    buf[2] = ((c >> 6) & 0x3F) | 0x80;
    buf[3] = ((c >> 0) & 0x3F) | 0x80;
    buf[4] = '\0';
    return 4;
  }
}

static json_utf8rune getrunefromstraux(const char *s, int clen) {
  const unsigned char *p = (const unsigned char *)s;
  json_utf8rune rune;

  switch (clen) {
  case 1: /* ascii? */
    rune = p[0];
    break;
  case 2:
    rune = (p[0] & 0x1f) << 6L;
    rune |= p[1] & 0x3f;
    break;
  case 3:
    rune = (p[0] & 0x0f) << 12L;
    rune |= (p[1] & 0x3f) << 6L;
    rune |= p[2] & 0x3f;
    break;
  case 4:
    rune = (p[0] & 0x07) << 18L;
    rune |= (p[1] & 0x3f) << 12L;
    rune |= (p[2] & 0x3f) << 6L;
    rune |= p[3] & 0x3f;
    break;
  default:
    return UTF8_BADRUNE;
  }

  return utf8validrune(rune) ? rune : UTF8_BADRUNE;
}

/* Ensure that `s' consists of VALID UTF-8 sequence. */
static json_utf8rune getrunefromstr(const char *s, int *clen) {
  assert(s != NULL && clen != NULL);
  *clen = utf8clen1((unsigned char)s[0] & 0xFF);
  return getrunefromstraux(s, *clen);
}

static json_utf8rune getrunefromst(JsonParser *parser) {
  json_utf8rune rune;
  char chbuf[UTF8_NCHBUF];
  int c, clen, i, j, lenchbuf = 0;

  assert(parser->st != NULL);

  if (parser->lenlabytes != 0) { /* do we have look ahead bytes? */
    c = (unsigned char)parser->labytes[--parser->lenlabytes] & 0xFF;
  } else {
    c = json_getc(parser->st);
    if (c == EOF)
      return UTF8_EOFRUNE;
  }

  clen = utf8clen1((unsigned char)c & 0xFF);

  if (clen == 0) /* invalid header? */
    goto invalid;
  if (clen == 1) /* ascii? */
    return (json_utf8rune)c;

  chbuf[lenchbuf++] = (unsigned char)c & 0xFF;

  for (i = 0; i < clen - 1; i++) {
    if (parser->lenlabytes != 0) /* do we have look ahead bytes? */
      c = (unsigned char)parser->labytes[--parser->lenlabytes] & 0xFF;
    else {
      c = json_getc(parser->st);
      if (c != EOF) {
        chbuf[lenchbuf++] = (unsigned char)c;
        if ((c & 0xc0) == 0x80) /* continuation octet? */
          continue;
      }
    }
    goto invalid; /* invalid UTF-8 sequence */
  }

  rune = getrunefromstraux(chbuf, clen);
  if (rune != UTF8_BADRUNE) /* valid rune? */
    return rune;
  /* FALLTHROUGH */

invalid:
  if (parser->flags & JSON_PARSER_USEREPCHR) {
    for (j = lenchbuf - 1; j > 0; j--) { /* return invalid trailing bytes */
      assert((size_t)parser->lenlabytes < sizeof(parser->labytes));
      parser->labytes[parser->lenlabytes++] = (unsigned char)chbuf[j];
    }
    return UTF8_REPLACEMENT_RUNE;
  }

  return UTF8_BADRUNE;
}

static json_utf8rune getruneaux(JsonParser *parser) {
  json_utf8rune rune;

  if (parser->peekrune == UTF8_EOFRUNE) { /* no lookahead rune read? */
    rune = getrunefromst(parser);         /* read it from stream */
    if (rune == UTF8_BADRUNE)
      errorat(parser, JSON_EBADRUNE, JSON_FALSE);
  } else {
    rune = parser->peekrune;         /* get lookahead as just read rune */
    parser->peekrune = UTF8_EOFRUNE; /* now lookahead rune is wasted */
  }

  return rune;
}

static void ungetrune(JsonParser *parser, json_utf8rune rune) {
  assert(rune != UTF8_BADRUNE);

  if (rune == UTF8_EOFRUNE)
    return; /* ignore canceling EOF */

  assert(parser->peekrune == UTF8_EOFRUNE); /* we can cancel only one rune */
  parser->peekrune = rune;
}

static json_utf8rune getrune(JsonParser *parser) {
  json_utf8rune c = getruneaux(parser);

  if (c == UTF8_BADRUNE)
    return UTF8_BADRUNE;

  if (c == '\n')
    goto newline;

  if (c == '\r') {
    c = getruneaux(parser);
    if (c == UTF8_BADRUNE)
      return UTF8_BADRUNE;
    if (c == '\n') /* CRLF? */
      goto newline;
    /* just \r? */
    ungetrune(parser, c);
    goto newline;
  }

  if (rune_isnewline(c))
    goto newline;

  if (parser->colno + 1 < parser->colno) { /* overflow? */
    errorat(parser, JSON_EBIGCOLNO, JSON_FALSE);
    return UTF8_BADRUNE;
  }

  parser->colno++;

  return c; /* not newline */

newline:
  if (parser->lineno + 1 < parser->lineno) { /* overflow? */
    errorat(parser, JSON_EBIGLINENO, JSON_FALSE);
    return UTF8_BADRUNE;
  }

  parser->lineno++;
  parser->colno = 0;

  return '\n';
}

/*
 * Endian: platform-depended.
 * Return codes:
 *   0 - error (no UTF-16 octets).
 *   1 - rune takes one UTF-16 octet.
 *   2 - rune takes two UTF-16 octets.
 */
static int utf8rune2utf16(utf8u16 buf[UTF8_NCHBUF16], json_utf8rune rune) {
  assert(buf != NULL);

  if (!utf8validrune(rune))
    return 0;

  if (rune <= 0xFFFF) { /* Is it within UCS-2? (0000..FFFF) */
    buf[0] = (utf8u16)rune;
    return 1;
  }

  /*
   * Else it doesn't fit in UCS-2.
   * We need two UTF-16 octets to store it.
   */
  rune -= 0x10000; /* Make it within 20 bits. */
  /* Get high 10 bits and wrap it to surrogate range. */
  buf[0] = (rune >> 10) + UTF8_LOW_SURROGATE;
  /* Get low 10 bits and wrap it to surrogate range. */
  buf[1] = (rune & 0x3FF) + (UTF8_LOW_SURROGATE + 0x3FF + 1);

  return 2;
}

/*
 * }============================================================================
 * Memory manager
 * ============================================================================{
 */

static size_t hashstr(const char *s, size_t slen) {
  size_t i, h = 0;
  const unsigned char *p = (const unsigned char *)s;

  assert(s != NULL);

  for (i = 0; i < slen; i++)
    h = h * 31 + p[i];

  return h;
}

/* `s' is NOT \0 terminated!!! `slen' keeps its length in bytes. */
const JsonString *json_stabget(JsonStab *stab, JsonMem *mem, const char *s,
                               size_t slen) {
  JsonStabEntry **list, *node;
  assert(stab != NULL && mem != NULL && stab->size != 0);
  list = &stab->tab[hashstr(s, slen) % stab->size];

  for (node = *list; node != NULL; node = node->next) {
    if (node->s.len == slen &&           /* same length and ... */
        memcmp(node->s.s, s, slen) == 0) /* ... same content? */
      return &node->s;                   /* we found the string in this table */
  }

  /* The string not found? Add it to the table. */
  node = json_malloc(mem, sizeof(*node));
  if (node == NULL)
    return NULL;

  if (slen == 0) /* empty string? */
    node->s.s = NULL;
  else {
    node->s.s = json_malloc(mem, slen);
    if (node->s.s == NULL) {
      json_free(mem, node);
      return NULL;
    }
    memcpy(node->s.s, s, slen);
  }

  node->s.len = slen;
  node->next = *list;
  *list = node;

  return &node->s;
}

const JsonString *json_stabget_cstr(JsonStab *stab, JsonMem *mem,
                                    const char *s) {
  return json_stabget(stab, mem, s, strlen(s));
}

/*
 * Remove element from stab which key equals to `s'(`len').
 * `s' may be in any stab and just a not null-terminated string.
 * Returns 0 - success, -1 - no element with such key.
 */
int json_stabrm(JsonStab *stab, JsonMem *mem, const char *s, size_t slen) {
  JsonStabEntry **list, *node, *prev;

  assert(stab != NULL && mem != NULL && stab->size != 0);

  prev = NULL;
  list = &stab->tab[hashstr(s, slen) % stab->size];
  node = *list;

  if (node != NULL &&
      (node->s.len == slen &&
       memcmp(node->s.s, s, slen) == 0)) { /* head node holds the key? */
    *list = node->next;
    json_free(mem, node->s.s);
    json_free(mem, node);
    return 0; /* node removed */
  }

  /*
   * Search for the key to be deleted, keep track of the
   * previous node as we need to change 'prev->next'.
   */
  while (node != NULL &&
         (node->s.len == slen &&
          memcmp(node->s.s, s, slen) == 0)) { /* head node holds the key? */
    prev = node;
    node = node->next;
  }

  if (node == NULL) /* key wasn't present in linked list? */
    return -1;

  /* Unlink the node from linked list. */
  prev->next = node->next;
  json_free(mem, node->s.s);
  json_free(mem, node);
  return 0;
}

void *json_growvec(JsonMem *mem, void *v, size_t len, size_t *pcap,
                   size_t typesize, size_t nelemadd) {
  size_t mincap, cap;
  void *newp;

  assert(v != NULL && pcap != NULL && typesize != 0);

  cap = *pcap;

  if (len > (size_t)-1 - nelemadd) /* new length doesn't fit in `size_t'? */
    return NULL;                   /* overflow */
  if (len + nelemadd <= cap)       /* current capacity is still enough? */
    return v; /* we don't need to reallocate the memory block */

  /* The vector has to grow. Get its new capacity in elements */
  /* if minimum new vector capacity overflows */
  if (cap > (size_t)-1 - nelemadd)
    return NULL;            /* overflow */
  mincap = cap + nelemadd;  /* minimum capacity */
  if (cap > (size_t)-1 / 2) /* can't double capacity due to overflow? */
    cap = mincap;           /* take minimum capacity */
  else {
    size_t dblcap = cap * 2; /* doubled capacity */
    /* take minimum capacity if doubled capacity is not enough */
    cap = (dblcap < mincap) ? mincap : dblcap;
  }

  /* if new capacity in bytes doesn't fit in `size_t' */
  if (cap > (size_t)-1 / typesize)
    return NULL; /* overflow */

  newp = json_realloc(mem, v, cap * typesize);
  if (newp == NULL) /* failed to reallocate? */
    return NULL;    /* not enough memory */

  *pcap = cap;
  return newp;
}

void *json_cmalloc(JsonMem *mem, size_t nmemb, size_t size) {
  size_t nbytes = nmemb * size;
  assert(nmemb != 0 && size != 0);
  if (nbytes / size != nmemb) /* it doesn't fit in `size_t'? */
    return NULL;
  return json_malloc(mem, nbytes);
}

static int json_getcfn(JsonSt *st) {
  assert(st != NULL && st->userdata != NULL);
  return getc((FILE *)st->userdata);
}

static void json_putcfn(JsonSt *st, int c) {
  assert(st != NULL && st->userdata != NULL);
  (void)putc(c, (FILE *)st->userdata);
}

static void *json_mallocfn(JsonMem *mem, size_t n) {
  assert(n != 0);
  UNUSED(mem);
  return malloc(n);
}

static void *json_reallocfn(JsonMem *mem, void *p, size_t n) {
  UNUSED(mem);
  return realloc(p, n);
}

static void json_freefn(JsonMem *mem, void *p) {
  UNUSED(mem);
  free(p); /* `p' may be NULL. */
}

/*
 * }============================================================================
 * Lexical analyzer
 * ============================================================================{
 */

/* this function assumes that `c' is valid */
static int lexbuf_addc(JsonParser *parser, json_utf8rune c) {
  char cbuf[UTF8_NCHBUF];
  int i, clen = utf8fromrune(cbuf, c);
  char *newp =
      json_growvec(parser->mem, parser->lexbuf, parser->lenlexbuf,
                   &parser->sizelexbuf, sizeof(parser->lexbuf[0]), clen);

  if (newp == NULL) {
    errorat(parser, JSON_ENOMEM, JSON_FALSE);
    return -1;
  }

  parser->lexbuf = newp;

  /* NOTE: we iterate via index because the rune may be \0 too */
  for (i = 0; i < clen; i++)
    parser->lexbuf[parser->lenlexbuf++] = cbuf[i];

  return 0;
}

static int try_read_octhex(JsonParser *parser) {
  json_utf8rune c = getrune(parser);

  if (c == UTF8_BADRUNE)
    return -1;

  switch (c) {
  case 'x':
  case 'X': { /* hex? */
    int digitval;
    c = getrune(parser);
    if (c == UTF8_BADRUNE)
      return -1;
    digitval = rune_xdigit2ival(c);
    if (digitval == -1) {
      errorat(parser, JSON_ENUMXDIGIT, JSON_FALSE);
      return -1;
    }
    if (lexbuf_addc(parser, '0') != 0)
      return -1;
    if (lexbuf_addc(parser, 'x') != 0)
      return -1;
    do {
      if (lexbuf_addc(parser, "0123456789abcdef"[digitval]) != 0)
        return -1;
      c = getrune(parser);
      if (c == UTF8_BADRUNE)
        return -1;
      digitval = rune_xdigit2ival(c);
    } while (digitval != -1);
    break;
  }
  case 'b':
  case 'B': /* bin? */
    c = getrune(parser);
    if (c == UTF8_BADRUNE)
      return -1;
    if (c != '0' && c != '1') {
      errorat(parser, JSON_ENUMXDIGIT, JSON_FALSE);
      return -1;
    }

    if (lexbuf_addc(parser, '0') != 0)
      return -1;
    if (lexbuf_addc(parser, 'b') != 0)
      return -1;

    do {
      if (lexbuf_addc(parser, c) != 0)
        return -1;
      c = getrune(parser);
      if (c == UTF8_BADRUNE)
        return -1;
    } while (c == '0' || c == '1');

    break;
  case '0':
  case '1':
  case '2':
  case '3':
  case '4':
  case '5':
  case '6':
  case '7': /* oct? */
    if (lexbuf_addc(parser, '0') != 0)
      return -1;

    do {
      if (lexbuf_addc(parser, c) != 0)
        return -1;
      c = getrune(parser);
      if (c == UTF8_BADRUNE)
        return -1;
    } while (rune_octdigit2ival(c) != -1);

    break;
  default:
    /* Maybe floating point or just a zero? Anyway, get back just read
     * lookahead character. */
    ungetrune(parser, c);
    return 0;
  }

  ungetrune(parser, c);
  return 1;
}

static int read_floatpart(JsonParser *parser, JsonBool musthavedigits,
                          json_utf8rune first) {
  json_utf8rune c = first;
  assert(c == '.' || c == 'e' || c == 'E');

  if (c == '.') {
    if (lexbuf_addc(parser, c) != 0)
      return -1;

    c = getrune(parser); /* skip '.' */
    if (c == UTF8_BADRUNE)
      return -1;

    if (ascii_isdigit(c)) {
      do {
        if (lexbuf_addc(parser, c) != 0)
          return -1;
        c = getrune(parser);
        if (c == UTF8_BADRUNE)
          return -1;
      } while (ascii_isdigit(c));
    } else if (musthavedigits) { /* no digits but it must have them? */
      errorat(parser, JSON_ENUMDIGIT, JSON_FALSE);
      return -1;
    }
  }

  if (c == 'e' || c == 'E') {
    if (lexbuf_addc(parser, 'e') != 0)
      return -1;

    c = getrune(parser); /* skip 'e' or 'E' */
    if (c == UTF8_BADRUNE)
      return -1;

    if (c == '+') {
      c = getrune(parser); /* skip "+" */
      if (c == UTF8_BADRUNE)
        return -1;
    } else if (c == '-') {
      if (lexbuf_addc(parser, c) != 0)
        return -1;
      c = getrune(parser); /* skip "-" */
      if (c == UTF8_BADRUNE)
        return -1;
    }

    if (!ascii_isdigit(c)) {
      errorat(parser, JSON_ENUMDIGIT, JSON_FALSE);
      return -1;
    }

    do {
      if (lexbuf_addc(parser, c) != 0)
        return -1;
      c = getrune(parser);
      if (c == UTF8_BADRUNE)
        return -1;
    } while (ascii_isdigit(c));
  }

  ungetrune(parser, c);
  return 0;
}

static int read_numeric(JsonParser *parser, json_utf8rune first) {
  json_utf8rune c = first;
  int ret;

  assert(ascii_isdigit(c) || c == '.' || c == '+' || c == '-');
  parser->lenlexbuf = 0;

  if (c == '+') {
    c = getrune(parser); /* skip "+" */
    if (c == UTF8_BADRUNE)
      return -1;
  } else if (c == '-') { /* the number is negative? */
    if (lexbuf_addc(parser, c) != 0)
      return -1;
    c = getrune(parser); /* skip "-" */
    if (c == UTF8_BADRUNE)
      return -1;
  }

  if (c == '.') {
    ret = read_floatpart(parser, JSON_TRUE, c);
    if (ret == -1)
      return -1;
    return TK_FLT;
  }

  if (c == '0') {
    ret = try_read_octhex(parser);
    if (ret == 1) /* hex or oct? */
      return TK_INT;
    else if (ret == -1) /* error? */
      return -1;
    /* just zero or floating point? */
  }

  if (ascii_isdigit(c)) {
    do {
      if (lexbuf_addc(parser, c) != 0)
        return -1;
      c = getrune(parser);
      if (c == UTF8_BADRUNE)
        return -1;
    } while (ascii_isdigit(c));
  }

  if (c != '.' && c != 'e' && c != 'E') {
    ungetrune(parser, c);
    return TK_INT;
  }

  if (read_floatpart(parser, JSON_FALSE, c) == -1)
    return -1;

  return TK_FLT;
}

/*
 * @ndigits - number of digits to parse. Must be in 0..4 range.
 * returns:
 *   UTF8_BADRUNE - if bad rune
 *   UTF8_EOFRUNE - if next rune is not hex digit
 *   val          - another value on success
 */
static json_utf8rune read_xdigits(JsonParser *parser, int ndigits) {
  json_utf8rune val = 0;

  assert(ndigits >= 0 && ndigits <= 4); /* at most 16-bit number */

  while (ndigits-- > 0) {
    int digitval;
    json_utf8rune c = getrune(parser);
    if (c == UTF8_BADRUNE)
      return UTF8_BADRUNE;
    digitval = rune_xdigit2ival(c);
    if (digitval == -1)
      return UTF8_EOFRUNE;
    val = (val << 4) | digitval;
  }

  return val;
}

/* returns UTF8_EOFRUNE on error */
static json_utf8rune read_utf16esc(JsonParser *parser) {
  json_utf8rune c = read_xdigits(parser, 4);

  if (c == UTF8_BADRUNE)
    return UTF8_EOFRUNE;

  if (c == UTF8_EOFRUNE) {
    errorat(parser, JSON_EXDIGIT, JSON_FALSE);
    return UTF8_EOFRUNE;
  }

  /* Is the rune within one UTF-16 octet? */
  if (utf8issurrogate(c)) {
    json_utf8rune c1 = getrune(parser);
    if (c1 == UTF8_BADRUNE)
      return UTF8_EOFRUNE;
    if (c1 != '\\')
      goto uesc2;
    c1 = getrune(parser);
    if (c1 == UTF8_BADRUNE)
      return UTF8_EOFRUNE;
    if (c1 != 'u')
      goto uesc2;
    c1 = read_xdigits(parser, 4);
    if (c1 == UTF8_BADRUNE)
      return UTF8_EOFRUNE;
    if (c1 == UTF8_EOFRUNE)
      goto uesc2;
    c = (c - UTF8_LOW_SURROGATE) << 10;
    c |= c1 - (UTF8_LOW_SURROGATE + 0x3FF + 1);
    c += 0x10000;
  }

  if (!utf8validrune(c)) {
    errorat(parser, JSON_EUBADC, JSON_FALSE);
    return UTF8_EOFRUNE;
  }

  return c;

uesc2:
  errorat(parser, JSON_EUESC2, JSON_FALSE);
  return UTF8_EOFRUNE;
}

static int read_string(JsonParser *parser, json_utf8rune startch) {
  json_utf8rune c;
  parser->lenlexbuf = 0;
  while ((c = getrune(parser)) != startch) {
    if (c == UTF8_BADRUNE)
      return -1;

    if (c == UTF8_EOFRUNE)
      goto eofinstr;

    if (c == '\\') {
      c = getrune(parser);
      if (c == UTF8_BADRUNE)
        return -1;
      if (c == UTF8_EOFRUNE)
        goto eofinstr;
      switch (c) {
      case 'n':
        c = '\n';
        break;
      case 't':
        c = '\t';
        break;
      case 'b':
        c = '\b';
        break;
      case 'r':
        c = '\r';
        break;
      case 'f':
        c = '\f';
        break;
      case 'a':
        c = '\a';
        break;
      case 'v':
        c = '\v';
        break;
      case 'e':
        c = '\033';
        break;
      case '0':
      case '1':
      case '2':
      case '3':
      case '4':
      case '5':
      case '6':
      case '7': {
        int digitval;
        json_utf8rune c1;
        c = rune_octdigit2ival(c);
        assert(c != -1);
        c1 = getrune(parser);
        if (c1 == UTF8_BADRUNE)
          return -1;
        digitval = rune_octdigit2ival(c1);
        if (digitval == -1)
          ungetrune(parser, c1);
        else {
          c = (c << 3) | digitval;
          c1 = getrune(parser);
          if (c1 == UTF8_BADRUNE)
            return -1;
          digitval = rune_octdigit2ival(c1);
          /* we have 3rd hex digit and it doesn't overflow? */
          if (digitval != -1 && ((c << 3) | digitval) <= 255)
            c = (c << 3) | digitval;
          else
            ungetrune(parser, c1);
        }
        break;
      }
      case 'x':
        c = read_xdigits(parser, 2);
        if (c == UTF8_BADRUNE)
          return -1;
        if (c == UTF8_EOFRUNE) {
          errorat(parser, JSON_EXDIGIT, JSON_FALSE);
          return -1;
        }
        break;
      case 'u':
        c = read_utf16esc(parser);
        if (c == UTF8_EOFRUNE)
          return -1;
        break;
      }
    }

    if (lexbuf_addc(parser, c) != 0)
      return -1;
  }

  return TK_STR;

eofinstr:
  errorat(parser, JSON_EEOFINSTR, JSON_FALSE);
  return -1;
}

static int read_ident(JsonParser *parser) {
  parser->lenlexbuf = 0;
  for (;;) {
    json_utf8rune c = getrune(parser);
    if (c == UTF8_BADRUNE)
      return -1;
    if (!ascii_islalnum(c)) {
      ungetrune(parser, c);
      return 0;
    }
    if (lexbuf_addc(parser, c) != 0)
      return -1;
  }
}

static int read_keyword(JsonParser *parser, json_utf8rune first) {
  static const struct {
    const char *name;
    size_t len;
    int tokenno;
  } keywords[] = {{"true", sizeof("true") - 1, TK_TRUE},
                  {"false", sizeof("false") - 1, TK_FALSE},
                  {"null", sizeof("null") - 1, TK_NULL},
                  {NULL, 0, 0}};
  size_t i;

  ungetrune(parser, first);

  if (read_ident(parser) != 0)
    return -1;

  for (i = 0; keywords[i].name != NULL; i++) {
    if (parser->lenlexbuf == keywords[i].len &&
        memcmp(parser->lexbuf, keywords[i].name, keywords[i].len) == 0)
      return keywords[i].tokenno;
  }

  /* Not a keyword? May we use this identifier as string literal? */
  if (parser->flags & JSON_PARSER_IDENTSTR) {
    /* use this identifier as string literal */
    return TK_STR;
  } else {
    errorat(parser, JSON_EIDENT, JSON_TRUE); /* not allowed */
  }

  return -1;
}

static int lex_(JsonParser *parser) {
  json_utf8rune c;

again: /* skip whitespace */
  while ((c = getrune(parser)) != UTF8_EOFRUNE) {
    if (c == UTF8_BADRUNE)
      return -1;
    if (c == 0) /* \0? */
      continue;
    if (!rune_isspace(c))
      break;
  }

  parser->lexlineno = parser->lineno;
  parser->lexcolno = parser->colno;

  switch (c) {
  case UTF8_EOFRUNE:
    return TK_EOF;
  case '0':
  case '1':
  case '2':
  case '3':
  case '4':
  case '5':
  case '6':
  case '7':
  case '8':
  case '9':
  case '.':
  case '+':
  case '-': /* numeric? */
    return read_numeric(parser, c);
  case '"': /* string */
    return read_string(parser, c);
  case '\'': /* string */
    if (parser->flags & JSON_PARSER_SQSTRINGS)
      return read_string(parser, c);
    return c;
  case '#': /* single-line comment? */
    if (!(parser->flags & JSON_PARSER_COMMENTS))
      return c;
    goto single_line_comment;
  case '/':
    if (!(parser->flags & JSON_PARSER_COMMENTS))
      return c;
    c = getrune(parser);
    if (c == UTF8_BADRUNE)
      return -1;
    if (c == '/') { /* single-line comment? */
    single_line_comment:
      do {
        c = getrune(parser);
        if (c == UTF8_BADRUNE)
          return -1;
      } while (c != UTF8_EOFRUNE && !rune_isnewline(c));
      goto again;          /* try to get token for parser */
    } else if (c == '*') { /* multi-line comment? */
      for (;;) {
        c = getrune(parser);
        if (c == UTF8_BADRUNE)
          return -1;

        if (c == '*') {
          do {
            c = getrune(parser);
            if (c == UTF8_BADRUNE)
              return -1;
          } while (c == '*');

          if (c == '/') {
            goto again; /*
                         * The comment has been ignored.
                         * Try to get token for parser.
                         */
          }
        }

        if (c == UTF8_EOFRUNE) {
          errorat(parser, JSON_EMLCOMEOF, JSON_FALSE);
          return -1;
        }
      }
    } else { /* not a comment? */
      ungetrune(parser, c);
      return '/';
    }
  default:
    if (ascii_islalpha(c))
      return read_keyword(parser, c);
    if (c > 127) /* not ascii? */
      return TK_UNICODE;
    return c;
  }
}

static int lex(JsonParser *parser) {
  int tokenno = lex_(parser);
  parser->tokenno = tokenno;
  return tokenno;
}

/*
 * }============================================================================
 * Parser (recursive descent)
 * ============================================================================{
 */

static int init_svalue(JsonParser *parser, JsonValue *val,
                       JsonValType valtype) {
  val->type = valtype;
  val->u.s = json_stabget(parser->stab, parser->mem, parser->lexbuf,
                          parser->lenlexbuf);

  if (val->u.s == NULL) {
    errorat(parser, JSON_ENOMEM, JSON_TRUE);
    return -1;
  }

  return lex(parser) == -1 ? -1 : 0;
}

static int parse_value(JsonParser *parser, JsonValue *val) {
  switch (parser->tokenno) {
  case TK_STR:
    return init_svalue(parser, val, JSON_VAL_STR);
  case TK_INT:
    return init_svalue(parser, val, JSON_VAL_INT);
  case TK_FLT:
    return init_svalue(parser, val, JSON_VAL_FLT);
  case '{':
    val->type = JSON_VAL_OBJ;
    val->u.obj = parse_object(parser);
    return (val->u.obj == NULL) ? -1 : 0;
  case '[':
    val->type = JSON_VAL_ARR;
    val->u.arr = parse_array(parser);
    return (val->u.arr == NULL) ? -1 : 0;
  case TK_TRUE:
    val->type = JSON_VAL_BOOL;
    val->u.istrue = JSON_TRUE;
    return lex(parser) == -1 ? -1 : 0; /* skip 'true' */
  case TK_FALSE:
    val->type = JSON_VAL_BOOL;
    val->u.istrue = JSON_FALSE;
    return lex(parser) == -1 ? -1 : 0; /* skip 'false' */
  case TK_NULL:
    val->type = JSON_VAL_NULL;
    return lex(parser) == -1 ? -1 : 0; /* skip 'null' */
  default:
    errorat(parser, JSON_EVAL, JSON_TRUE);
    return -1;
  }
}

static int list_sep(JsonParser *parser, int closing_token) {
  if (parser->flags &
      (JSON_PARSER_VERY_RESTRICTED_COMMAS | JSON_PARSER_RESTRICTED_COMMAS)) {
    if (parser->tokenno != ',')
      return 0;
  } else {
    if (parser->tokenno == closing_token)
      return 0;
  }
  if (parser->tokenno == ',') {
    if (lex(parser) == -1) /* skip ',' */
      return -1;
    if ((parser->flags & JSON_PARSER_VERY_RESTRICTED_COMMAS) == 0) {
      if (parser->tokenno == closing_token)
        return 0; /* optional ',' */
    }
  }
  return 1;
}

static int parse_elems(JsonParser *parser, JsonArray *arr) {
  int ret;
  JsonValue *val = json_arraynewval(arr, parser->mem);

  if (val == NULL)
    goto nomem;

  if (parse_value(parser, val) != 0)
    return -1;

  while ((ret = list_sep(parser, ']')) == 1) {
    val = json_arraynewval(arr, parser->mem);
    if (val == NULL)
      goto nomem;
    if (parse_value(parser, val) != 0)
      return -1;
  }

  return (ret == -1) ? -1 : 0;

nomem:
  errorat(parser, JSON_ENOMEM, JSON_TRUE);
  return -1;
}

static JsonArray *parse_array(JsonParser *parser) {
  JsonArray *arr;

  assert(parser->tokenno == '[');

  if (lex(parser) == -1)
    return NULL;

  if (parser->tokenno == ']') { /* empty array? */
    arr = json_newarray(parser->mem, JSON_FALSE);
    if (arr == NULL)
      goto nomem;
  } else {
    arr = json_newarray(parser->mem, JSON_TRUE);
    if (arr == NULL)
      goto nomem;
    if (parse_elems(parser, arr) != 0)
      goto free_array;
    if (parser->tokenno != ']') {
      errorat(parser, JSON_ERBRAK, JSON_TRUE);
      goto free_array;
    }
  }

  if (lex(parser) == -1) /* skip ']' */
    goto free_array;

  return arr;

nomem:
  errorat(parser, JSON_ENOMEM, JSON_TRUE);
  return NULL;

free_array:
  json_freearray(arr, parser->mem);
  return NULL;
}

static int parse_pair(JsonParser *parser, JsonObject *obj) {
  const JsonString *key;
  JsonValue val;
  JsonBool uniqfields = ((parser->flags & JSON_PARSER_OBJNOUNIF) == 0);

  if (parser->tokenno != TK_STR) {
    errorat(parser, JSON_ESTR, JSON_TRUE);
    return -1;
  }

  key = json_stabget(parser->stab, parser->mem, parser->lexbuf,
                     parser->lenlexbuf);
  if (key == NULL) {
    errorat(parser, JSON_ENOMEM, JSON_TRUE);
    return -1;
  }

  if (lex(parser) == -1) /* skip string literal */
    return -1;

  if (parser->tokenno == ':') {
    if (lex(parser) == -1) /* skip ':' */
      return -1;
  } else {
    if ((parser->flags & JSON_PARSER_OPTCOLON) == 0) {
      errorat(parser, JSON_ECOLON, JSON_TRUE);
      return -1;
    }
  }

  if (parse_value(parser, &val) != 0)
    goto free_value;
  if (json_objectaddpair(obj, parser->mem, key, &val, uniqfields) != 0) {
    errorat(parser, JSON_ENOMEM, JSON_TRUE);
    goto free_value;
  }

  return 0;

free_value:
  json_freevaluedata(&val, parser->mem);
  return -1;
}

static int parse_members(JsonParser *parser, JsonObject *obj) {
  int ret;
  if (parse_pair(parser, obj) != 0)
    return -1;
  while ((ret = list_sep(parser, '}')) == 1) {
    if (parse_pair(parser, obj) != 0)
      return -1;
  }
  return (ret == -1) ? -1 : 0;
}

static JsonObject *parse_object(JsonParser *parser) {
  JsonObject *obj = NULL;

  assert(parser->tokenno == '{');

  if (lex(parser) == -1) /* skip '{' */
    goto fail;

  if (parser->tokenno == '}') { /* empty object? */
    obj = json_newobject(parser->mem, JSON_FALSE);
    if (obj == NULL)
      goto nomem;
  } else {
    obj = json_newobject(parser->mem, JSON_TRUE);
    if (obj == NULL)
      goto nomem;
    if (parse_members(parser, obj) != 0)
      goto fail;
    if (parser->tokenno != '}') {
      errorat(parser, JSON_ERBRACE, JSON_TRUE);
      goto fail;
    }
  }
  if (lex(parser) == -1) /* skip '}' */
    goto fail;
  return obj;
nomem:
  errorat(parser, JSON_ENOMEM, JSON_TRUE);
  /* FALLTHROUGH */
fail:
  json_freeobject(obj, parser->mem);
  return NULL;
}

JsonValue *json_parse(JsonParser *parser, unsigned flags) {
  JsonValue *val;

  parser->errcode = JSON_OK;
  parser->flags = flags;

  if (lex(parser) == -1) /* read very first token */
    return NULL;
  if (parser->tokenno == TK_EOF) /* empty stream */
    return NULL;

  val = json_newvalue(parser->mem);
  if (val == NULL) {
    errorat(parser, JSON_ENOMEM, JSON_FALSE);
    return NULL;
  }

  if (parse_value(parser, val) != 0)
    goto free_value;
  if (parser->tokenno != TK_EOF) {
    errorat(parser, JSON_EEOF, JSON_TRUE);
    goto free_value;
  }
  return val;

free_value:
  json_freevalue(val, parser->mem);
  return NULL;
}

/*
 * }============================================================================
 * Allocators
 * ============================================================================{
 */

void json_initmem(JsonMem *mem) {
  mem->userdata = NULL;
  mem->mallocfn = json_mallocfn;
  mem->reallocfn = json_reallocfn;
  mem->freefn = json_freefn;
}

void json_stfopen(JsonSt *st, FILE *fp) {
  st->getcfn = json_getcfn;
  st->putcfn = json_putcfn;
  st->userdata = (void *)fp;
}

int json_initparser(JsonParser *parser, JsonMem *mem, JsonSt *st,
                    JsonStab *stab) {
  parser->mem = mem;
  parser->st = st;
  parser->stab = stab;
  parser->lineno = parser->lexlineno = parser->errlineno = 0;
  parser->colno = parser->lexcolno = parser->errcolno = 0;
  parser->lenlabytes = 0;
  parser->peekrune = UTF8_EOFRUNE;
  /* Allocate memory for lexeme buffer. */
  parser->lenlexbuf = 0;
  parser->sizelexbuf = NLEXBUF_INITIAL;
  parser->lexbuf =
      json_cmalloc(mem, parser->sizelexbuf, sizeof(parser->lexbuf[0]));
  if (parser->lexbuf == NULL)
    return -1;
  return 0;
}

int json_initstab(JsonStab *stab, JsonMem *mem, size_t size) {
  size_t i;

  stab->size = size;
  stab->tab = json_cmalloc(mem, size, sizeof(stab->tab[0]));

  if (stab->tab == NULL)
    return -1;
  for (i = 0; i < size; i++)
    stab->tab[i] = NULL;

  return 0;
}

JsonObject *json_newobject(JsonMem *mem, JsonBool allocpairs) {
  JsonObject *obj = json_malloc(mem, sizeof(*obj));
  if (obj == NULL)
    return NULL;

  obj->len = 0;

  if (allocpairs) {
    obj->size = JSON_INIT_OBJ_SIZE;
    obj->pairs = json_cmalloc(mem, obj->size, sizeof(obj->pairs[0]));
    if (obj->pairs == NULL) {
      json_free(mem, obj);
      return NULL;
    }
  } else {
    obj->size = 0;
    obj->pairs = NULL;
  }

  return obj;
}

JsonArray *json_newarray(JsonMem *mem, JsonBool allocate) {
  JsonArray *arr = json_malloc(mem, sizeof(*arr));
  if (arr == NULL)
    return NULL;

  arr->len = 0;

  if (allocate) {
    arr->size = JSON_INIT_ARR_SIZE;
    arr->vals = json_cmalloc(mem, arr->size, sizeof(arr->vals[0]));
    if (arr->vals == NULL) {
      json_free(mem, arr);
      return NULL;
    }
  } else {
    arr->size = 0;
    arr->vals = NULL;
  }

  return arr;
}

JsonValue *json_arraynewval(JsonArray *arr, JsonMem *mem) {
  JsonValue *vals = json_growvec(mem, arr->vals, arr->len, &arr->size,
                                 sizeof(arr->vals[0]), 1);
  if (vals == NULL) /* can't grow? */
    return NULL;

  arr->vals = vals;
  return &arr->vals[arr->len++];
}

JsonValue *json_newvalue(JsonMem *mem) {
  return json_malloc(mem, sizeof(JsonValue));
}

int json_objectaddpair(JsonObject *obj, JsonMem *mem, const JsonString *key,
                       const JsonValue *val, JsonBool unifyfields) {
  JsonPair *pairs;

  if (unifyfields) {
    size_t i;
    for (i = 0; i < obj->len; i++) {
      /* if the current pair with the key already exists? */
      if (json_eqstr(obj->pairs[i].key, key)) {
        JsonValue *v = &obj->pairs[i].val;
        json_freevaluedata(v, mem); /* free previous value */
        *v = *val;                  /* set new value to the pair */
        return 0; /* value of the pair has been successfully changed */
      }
    }
  }

  /* pair with such key doesn't exist? Grow vector. */
  pairs = json_growvec(mem, obj->pairs, obj->len, &obj->size,
                       sizeof(obj->pairs[0]), 1);
  if (pairs == NULL) /* can't grow? */
    return -1;

  obj->pairs = pairs;
  obj->pairs[obj->len].key = key;
  obj->pairs[obj->len].val = *val;
  obj->len++;

  return 0;
}

int json_objectaddpair_cstr(JsonObject *obj, JsonStab *stab, JsonMem *mem,
                            const char *key, const JsonValue *val,
                            JsonBool unifyfields) {
  const JsonString *jkey = json_stabget(stab, mem, key, strlen(key));
  if (jkey == NULL)
    return -1;
  return json_objectaddpair(obj, mem, jkey, val, unifyfields);
}

int json_addcstrpair(JsonObject *obj, JsonStab *stab, JsonMem *mem,
                     const char *key, const char *val, JsonValType stype,
                     JsonBool unifyfields) {
  const JsonString *jkey;
  JsonValue jval;

  assert(obj != NULL && stab != NULL && mem != NULL && key != NULL &&
         val != NULL);
  assert(stype == JSON_VAL_STR || stype == JSON_VAL_FLT ||
         stype == JSON_VAL_INT);

  jkey = json_stabget(stab, mem, key, strlen(key));
  if (jkey == NULL)
    return -1;

  jval.type = stype;
  jval.u.s = json_stabget(stab, mem, val, strlen(val));
  if (jval.u.s == NULL ||
      json_objectaddpair(obj, mem, jkey, &jval, unifyfields) != 0)
    return -1;

  return 0;
}

JsonObject *json_dupobj(const JsonObject *obj, JsonMem *mem) {
  JsonObject *result;

  if (obj == NULL)
    return NULL;

  assert(mem != NULL);

  result = json_malloc(mem, sizeof(*result));
  if (result == NULL)
    return NULL;

  result->size = obj->size;

  if (obj->pairs == NULL) {
    result->pairs = NULL;
    result->len = 0;
  } else {
    size_t i;

    result->pairs = json_cmalloc(mem, result->size, sizeof(result->pairs[0]));

    if (result->pairs == NULL) {
      json_free(mem, result);
      return NULL;
    }

    for (i = 0; i < obj->len; i++) {
      JsonValue *pret;
      result->pairs[i].key = obj->pairs[i].key;
      pret = json_dupvalaux(&result->pairs[i].val, &obj->pairs[i].val, mem);
      if (pret == NULL) {
        result->len = i;
        json_freeobject(result, mem);
        return NULL;
      }
    }

    result->len = obj->len;
  }

  return result;
}

JsonArray *json_duparr(const JsonArray *arr, JsonMem *mem) {
  JsonArray *result;

  if (arr == NULL)
    return NULL;

  assert(mem != NULL);

  result = json_malloc(mem, sizeof(*result));
  if (result == NULL)
    return NULL;

  result->size = arr->size;

  if (arr->vals == NULL) {
    result->vals = NULL;
    result->len = 0;
  } else {
    size_t i;

    result->vals = json_cmalloc(mem, result->size, sizeof(result->vals[0]));
    if (result->vals == NULL) {
      json_free(mem, result);
      return NULL;
    }

    for (i = 0; i < arr->len; i++) {
      JsonValue *pret;
      pret = json_dupvalaux(&result->vals[i], &arr->vals[i], mem);
      if (pret == NULL) {
        result->len = i;
        json_freearray(result, mem);
        return NULL;
      }
    }

    result->len = arr->len;
  }

  return result;
}

JsonValue *json_dupvalaux(JsonValue *result, const JsonValue *val,
                          JsonMem *mem) {
  assert(val != NULL && mem != NULL);

  if (result == NULL)
    return NULL;

  result->type = val->type;

  switch (val->type) {
  case JSON_VAL_ARR:
    result->u.arr = json_duparr(val->u.arr, mem);
    if (result->u.arr == NULL)
      return NULL;
    break;
  case JSON_VAL_OBJ:
    result->u.obj = json_dupobj(val->u.obj, mem);
    if (result->u.obj == NULL)
      return NULL;
    break;
  case JSON_VAL_BOOL:
    result->u.istrue = val->u.istrue;
    break;
  case JSON_VAL_FLT:
  case JSON_VAL_INT:
  case JSON_VAL_STR:
    result->u.s = val->u.s;
    break;
  case JSON_VAL_NULL:
    /* nothing */
    break;
  default:
    assert(!"Unknown type to duplicate");
    break;
  }

  return result;
}

JsonValue *json_dupval(const JsonValue *val, JsonMem *mem) {
  if (val == NULL)
    return NULL;
  else {
    JsonValue *result, *pret;
    result = json_newvalue(mem);
    if (result == NULL)
      return NULL;
    pret = json_dupvalaux(result, val, mem);
    if (pret == NULL)
      json_freevalue(result, mem);
    return pret;
  }
}

/*
 * }============================================================================
 * "free" functions
 * ============================================================================{
 */

void json_freevaluedata(JsonValue *val, JsonMem *mem) {
  assert(mem != NULL);

  if (val == NULL)
    return;

  if (val->type == JSON_VAL_ARR)
    json_freearray(val->u.arr, mem);
  else if (val->type == JSON_VAL_OBJ)
    json_freeobject(val->u.obj, mem);
}

void json_freearray(JsonArray *arr, JsonMem *mem) {
  if (arr == NULL)
    return;

  if (arr->vals != NULL) {
    size_t i;
    for (i = 0; i < arr->len; i++)
      json_freevaluedata(&arr->vals[i], mem);
    json_free(mem, arr->vals);
  }

  json_free(mem, arr);
}

void json_freeobject(JsonObject *obj, JsonMem *mem) {
  size_t i;

  if (obj == NULL)
    return;

  for (i = 0; i < obj->len; i++)
    json_freevaluedata(&obj->pairs[i].val, mem);

  json_free(mem, obj->pairs);
  json_free(mem, obj);
}

void json_freevalue(JsonValue *val, JsonMem *mem) {
  json_freevaluedata(val, mem);
  json_free(mem, val);
}

void json_freestab(JsonStab *stab, JsonMem *mem) {
  size_t i;

  for (i = 0; i < stab->size; i++) {
    JsonStabEntry *node, *next;
    for (node = stab->tab[i]; node != NULL; node = next) {
      next = node->next;
      json_free(mem, node->s.s);
      json_free(mem, node);
    }
  }

  json_free(mem, stab->tab);
}

void json_freeparser(JsonParser *parser) {
  json_free(parser->mem, parser->lexbuf);
}

int json_obj_rm(JsonObject *obj, const JsonString *key, JsonMem *mem) {
  size_t i;

  if (obj->pairs == NULL) /* no pairs */
    return -1;

  for (i = 0; i < obj->len; i++) {
    if (json_eqstr(obj->pairs[i].key, key)) { /* pair with the key found? */
      json_freevaluedata(&obj->pairs[i].val, mem);
      if (i != obj->len - 1) {
        memmove(&obj->pairs[i], &obj->pairs[i + 1],
                (obj->len - i - 1) * sizeof(obj->pairs[0]));
      }
      obj->len--;
      return 0;
    }
  }

  return -1; /* -> pair with the key wasn't found */
}

int json_arr_rm(JsonArray *arr, size_t i, JsonMem *mem) {
  if (arr->vals == NULL || i >= arr->len)
    return -1; /* no such element */

  json_freevaluedata(&arr->vals[i], mem);

  if (i != arr->len - 1) {
    memmove(&arr->vals[i], &arr->vals[i + 1],
            (arr->len - i - 1) * sizeof(arr->vals[0]));
  }

  arr->len--;

  return 0;
}

/*
 * }============================================================================
 * JSON printer/serializer
 * ============================================================================{
 */

void json_print_cstr(JsonSt *stout, const char *s) {
  for (; *s != '\0'; s++)
    json_putc(stout, *s);
}

static void print_escbyte(JsonSt *stout, int byte, JsonBool upperhex) {
  char buf[4 + 1]; /* +1 to include \0 */
  switch (byte) {
  case '\n':
    sprintf(buf, "\\n");
    break;
  case '\t':
    sprintf(buf, "\\t");
    break;
  case '\b':
    sprintf(buf, "\\b");
    break;
  case '\r':
    sprintf(buf, "\\r");
    break;
  case '\f':
    sprintf(buf, "\\f");
    break;
  case '\a':
    sprintf(buf, "\\a");
    break;
  case '\v':
    sprintf(buf, "\\v");
    break;
  case '\033':
    sprintf(buf, "\\e");
    break;
  default:
    sprintf(buf, upperhex ? "\\x%.2X" : "\\x%.2x", (unsigned char)byte & 0xFF);
    break;
  }
  json_print_cstr(stout, buf);
}

static void print_utf16esc(JsonSt *stout, json_utf8rune rune,
                           JsonBool upperhex) {
  const char *fmt = upperhex ? "\\u%.4X" : "\\u%.4x";
  char buf[6 + 6 + 1]; /* +1 to include \0 */
  utf8u16 buf_utf16[UTF8_NCHBUF16];
  int n;

  n = utf8rune2utf16(buf_utf16, rune);
  if (n == 0) /* to avoid GCC warnings */
    return;

  sprintf(buf, fmt, buf_utf16[0] & 0xFFFF);

  if (n == 2)
    sprintf(buf + (sizeof(buf) - 1) / 2, fmt, buf_utf16[1] & 0xFFFF);

  json_print_cstr(stout, buf);
}

void json_print_str(JsonSt *stout, const JsonString *s, unsigned flags) {
  JsonBool upperhex = flags & JSON_PRINT_ESCUPPER;
  size_t i;
  for (i = 0; i < s->len; i++) {
    if (s->s[i] == '\\' || s->s[i] == '"') {
      json_putc(stout, '\\');
      json_putc(stout, s->s[i]);
      continue;
    }

    if ((flags & JSON_PRINT_ESCNASCII) && (s->s[i] & 0x80)) {
      /* Escape non-ascii using UTF-16. Get one rune from UTF-8
       * sequence */
      int clen;
      json_utf8rune rune = getrunefromstr((char *)&s->s[i], &clen);
      print_utf16esc(stout, rune, upperhex);
      i += clen - 1; /* skip UTF-8 octets of this rune */
    } else if ((flags & JSON_PRINT_ESCCTRL) && ascii_isctrl(s->s[i])) {
      /* escape control character */
      print_escbyte(stout, s->s[i], upperhex);
    } else {
      json_putc(stout, s->s[i]); /* just print UTF-8 octet */
    }
  }
}

void json_print_strliteral(JsonSt *stout, const JsonString *s, unsigned flags) {
  JsonBool isident;
  isident = (flags & JSON_PRINT_OPTIMIZE_STRS) && json_strisident(s);
  if (isident)
    json_print_str(stout, s, flags);
  else {
    json_putc(stout, '"');
    json_print_str(stout, s, flags);
    json_putc(stout, '"');
  }
}

static void print_indent(JsonSt *stout, unsigned long level,
                         const char *indent) {
  if (indent != NULL) {
    while (level-- > 0)
      json_print_cstr(stout, indent);
  }
}

static void printarr(JsonSt *stout, JsonArray *arr, unsigned long level,
                     const char *indent, unsigned flags) {
  size_t i;

  json_putc(stout, '[');

  if (arr->len != 0) {
    if (indent != NULL)
      json_putc(stout, '\n');

    for (i = 0; i < arr->len; i++) {
      print_indent(stout, level + 1, indent);
      printval(stout, &arr->vals[i], level + 1, indent, flags);

      if (flags & JSON_PRINT_ARRNOCOMMAS) {
        if (indent == NULL)
          json_putc(stout, ' ');
      } else {
        if ((flags & JSON_PRINT_ARROPTCOMMAS) != 0 || i != arr->len - 1)
          json_putc(stout, ',');
      }

      if (indent != NULL)
        json_putc(stout, '\n');
    }

    print_indent(stout, level, indent);
  }

  json_putc(stout, ']');
}

static void printobj(JsonSt *stout, JsonObject *obj, unsigned long level,
                     const char *indent, unsigned flags) {
  size_t i;

  if (obj->len == 0) {
    json_putc(stout, '{');
    json_putc(stout, '}');
    return;
  }

  json_putc(stout, '{');

  if (indent != NULL)
    json_putc(stout, '\n');

  for (i = 0; i < obj->len; i++) {
    JsonPair *pair = &obj->pairs[i];
    print_indent(stout, level + 1, indent);
    json_print_strliteral(stout, pair->key, flags);
    if (flags & JSON_PRINT_OPTCOLONS) {
      if (indent == NULL)
        json_putc(stout, ' ');
    } else {
      json_putc(stout, ':');
    }

    if (indent != NULL) {
      if ((flags & JSON_PRINT_ALLMAN) != 0 &&
          ((pair->val.type == JSON_VAL_ARR && pair->val.u.arr->len != 0) ||
           (pair->val.type == JSON_VAL_OBJ && pair->val.u.obj->len != 0))) {
        json_putc(stout, '\n');
        print_indent(stout, level + 1, indent);
      } else {
        json_putc(stout, ' ');
      }
    }

    printval(stout, &pair->val, level + 1, indent, flags);

    if (flags & JSON_PRINT_OBJNOCOMMAS) {
      if (indent == NULL)
        json_putc(stout, ' ');
    } else {
      if ((flags & JSON_PRINT_OBJOPTCOMMAS) != 0 || i != obj->len - 1)
        json_putc(stout, ',');
    }

    if (indent != NULL)
      json_putc(stout, '\n');
  }

  print_indent(stout, level, indent);
  json_putc(stout, '}');
}

JsonBool json_strisident(const JsonString *s) {
  size_t i;
  if (s->len == 0 || !ascii_islalpha((json_utf8rune)s->s[0]))
    return JSON_FALSE;
  for (i = 1; i < s->len; i++) {
    if (!ascii_islalnum((json_utf8rune)s->s[i]))
      return JSON_FALSE;
  }
  return JSON_TRUE;
}

static void printval(JsonSt *stout, const JsonValue *value, unsigned long level,
                     const char *indent, unsigned flags) {
  assert(value != NULL);
  switch (value->type) {
  case JSON_VAL_ARR: /* array */
    printarr(stout, value->u.arr, level, indent, flags);
    break;
  case JSON_VAL_BOOL: /* boolean */
    json_print_cstr(stout, value->u.istrue ? "true" : "false");
    break;
  case JSON_VAL_NULL: /* null */
    json_print_cstr(stout, "null");
    break;
  case JSON_VAL_INT:
  case JSON_VAL_FLT: /* number */
    json_print_str(stout, value->u.s, flags);
    break;
  case JSON_VAL_OBJ: /* object */
    printobj(stout, value->u.obj, level, indent, flags);
    break;
  case JSON_VAL_STR: /* string */
    json_print_strliteral(stout, value->u.s, flags);
    break;
  }
}

void json_printval(JsonSt *stout, const JsonValue *value, unsigned long level,
                   const char *indent, unsigned flags) {
  if (value == NULL)
    return;
  printval(stout, value, level, indent, flags);
  if (indent != NULL)
    json_putc(stout, '\n');
}

/*
 * }============================================================================
 * Selector
 * ============================================================================{
 */

JsonPair *json_objectfindpair(JsonObject *obj, const JsonString *key) {
  size_t i;
  for (i = 0; i < obj->len; i++) {
    if (json_eqstr(obj->pairs[i].key,
                   key)) /* pair with the key already exists? */
      return &obj->pairs[i];
  }
  return NULL; /* -> not found */
}

int json_initselector(JsonSelector *selector, JsonMem *mem, JsonStab *stab,
                      size_t initial_lexbuf) {
  selector->mem = mem;
  selector->stab = stab;
  selector->lenlexbuf = 0;
  selector->sizelexbuf = initial_lexbuf;
  selector->errcode = JSON_OK;
  selector->lexbuf =
      json_cmalloc(mem, selector->sizelexbuf, sizeof(selector->lexbuf[0]));

  if (selector->lexbuf == NULL)
    return -1;

  return 0;
}

static int selector_lexbuf_addc(JsonSelector *selector, json_utf8rune c) {
  char cbuf[UTF8_NCHBUF], *newp;
  int i, clen;

  clen = utf8fromrune(cbuf, c);

  if (clen == 0) {
    selector->errcode = JSON_EBADRUNE;
    return -1;
  }

  newp = json_growvec(selector->mem, selector->lexbuf, selector->lenlexbuf,
                      &selector->sizelexbuf, sizeof(selector->lexbuf[0]), clen);
  if (newp == NULL) {
    selector->errcode = JSON_ENOMEM;
    return -1;
  }

  selector->lexbuf = newp;

  /* NOTE: we iterate via index because the rune may be \0 too */
  for (i = 0; i < clen; i++)
    selector->lexbuf[selector->lenlexbuf++] = cbuf[i];

  return 0;
}

static json_utf8rune pathval_read_xdigits(JsonSelector *selector, int ndigits) {
  json_utf8rune val = 0;

  assert(ndigits >= 0 && ndigits <= 4); /* at most 16-bit number */

  while (ndigits-- > 0) {
    int digitval;
    int c = (unsigned char)*++selector->input & 0xFF;
    digitval = rune_xdigit2ival(c);
    if (digitval == -1) {
      selector->errcode = JSON_EXDIGIT;
      return UTF8_BADRUNE;
    }
    val = (val << 4) | digitval;
  }

  return val;
}

static int pathval_lex(JsonSelector *selector) {
  int c;

  for (;;) { /* skip whitespace */
    int clen;
    json_utf8rune rune = getrunefromstr(selector->input, &clen);
    if (!rune_isspace(rune))
      break;
    selector->input += clen;
  }

  c = (unsigned char)*selector->input & 0xFF;
  if (c == '\0')
    return TK_EOF;

  if (ascii_islalpha(c)) { /* identifier? */
    selector->lenlexbuf = 0;
    do {
      if (selector_lexbuf_addc(selector, c) != 0)
        return -1;
      selector->input++;
      c = (unsigned char)*selector->input & 0xFF;
    } while (ascii_islalnum(c));
    return TK_STR;
  }

  if (c == '"' || c == '\'') { /* string? */
    int delim = c;
    selector->input++; /* skip " or ' */
    selector->lenlexbuf = 0;
    while (*selector->input != delim) {
      if (*selector->input == '\0') {
        selector->errcode = JSON_ESNOTTERM;
        return -1;
      }
      c = (unsigned char)*selector->input & 0xFF;
      if (c == '\\') {
        selector->input++;
        c = (unsigned char)*selector->input & 0xFF;
        switch (c) {
        case 'n':
          c = '\n';
          break;
        case 't':
          c = '\t';
          break;
        case 'b':
          c = '\b';
          break;
        case 'r':
          c = '\r';
          break;
        case 'f':
          c = '\f';
          break;
        case 'a':
          c = '\a';
          break;
        case 'v':
          c = '\v';
          break;
        case 'e':
          c = '\033';
          break;
        case '0':
        case '1':
        case '2':
        case '3':
        case '4':
        case '5':
        case '6':
        case '7': {
          int digitval;
          json_utf8rune c1;
          c = rune_octdigit2ival(c);
          assert(c != -1);
          selector->input++; /* try to get next hex digit */
          c1 = (unsigned char)*selector->input & 0xFF;
          digitval = rune_octdigit2ival(c1);
          if (digitval == -1) { /* only one hex digit after \x? */
            selector->input--;
          } else {
            c = (c << 3) | digitval;
            selector->input++;
            c1 = (unsigned char)*selector->input & 0xFF;
            digitval = rune_octdigit2ival(c1);
            /* we have 3rd hex digit and it doesn't overflow? */
            if (digitval != -1 && ((c << 3) | digitval) <= 255)
              c = (c << 3) | digitval;
            else
              selector->input--;
          }
          break;
        }
        case 'x': {
          json_utf8rune c1 = pathval_read_xdigits(selector, 2);
          if (c1 == UTF8_BADRUNE)
            return -1;
          c = (unsigned char)c1;
          break;
        }
        case 'u': {
          c = pathval_read_xdigits(selector, 4);
          if (c == UTF8_BADRUNE)
            return -1;
          /* Is the rune within one UTF-16 octet? */
          if (utf8issurrogate(c)) {
            json_utf8rune c1;
            selector->input++;
            c1 = (unsigned char)*selector->input & 0xFF;
            if (c1 != '\\')
              goto uesc2;
            selector->input++;
            c1 = (unsigned char)*selector->input & 0xFF;
            if (c1 != 'u')
              goto uesc2;
            c1 = pathval_read_xdigits(selector, 4);
            if (c1 == UTF8_BADRUNE)
              goto uesc2;
            c = (c - UTF8_LOW_SURROGATE) << 10;
            c |= c1 - (UTF8_LOW_SURROGATE + 0x3FF + 1);
            c += 0x10000;
          }
          break;
        uesc2:
          selector->errcode = JSON_EUESC2;
          return -1;
        }
        }
      }
      if (selector_lexbuf_addc(selector, c) != 0)
        return -1;
      selector->input++;
    }
    selector->input++; /* skip " or ' */
    return TK_STR;
  }

  if (ascii_isdigit(c)) {
    size_t sidx = c - '0';
    for (;;) {
      int digitval;
      selector->input++;
      c = (unsigned char)*selector->input & 0xFF;
      if (!ascii_isdigit(c))
        break;
      digitval = c - '0';
      if (sidx > (size_t)-1 / 10 || sidx * 10 > (size_t)-1 - digitval) {
        selector->errcode = JSON_EBIGNUM; /* overflow */
        return -1;
      }
      sidx = sidx * 10 + digitval;
    }
    selector->token_idx = sidx;
    return TK_INT;
  }

  if (c >= 128) { /* not ascii? */
    selector->errcode = JSON_EUNEXPCHAR;
    return -1;
  }

  selector->input++;
  return c;
}

/* Ensure that `path' consists of VALID UTF-8 sequence. */
int json_pathval(JsonSelector *selector, JsonValue **dst, const JsonValue *root,
                 const char *path) {
  int token;

  assert(selector != NULL);

  selector->errcode = JSON_OK;
  selector->input = path;
  *dst = (JsonValue *)root;

  token = pathval_lex(selector);

  if (token == -1)
    return -1;
  if (token == TK_EOF) /* empty? Just get root value */
    return 0;

  do {
    if (token == '.') { /* get field? */
      const JsonString *fieldname;
      JsonPair *pair;
      token = pathval_lex(selector);
      if (token == -1)
        return -1;
      if (token != TK_STR) {
        selector->errcode = JSON_ESTR;
        return -1;
      }
      fieldname = json_stabget(selector->stab, selector->mem, selector->lexbuf,
                               selector->lenlexbuf);
      if (fieldname == NULL) {
        selector->errcode = JSON_ENOMEM;
        return -1;
      }
      if ((*dst)->type != JSON_VAL_OBJ) {
        selector->errcode = JSON_EFIELDTYPE;
        return -1;
      }
      pair = json_objectfindpair((*dst)->u.obj, fieldname);
      if (pair == NULL) {
        selector->errcode = JSON_EOBJNOENT;
        return -1;
      }
      *dst = &pair->val;
    } else if (token == '[') { /* index an array? */
      token = pathval_lex(selector);
      if (token == -1)
        return -1;
      if (token != TK_INT) {
        selector->errcode = JSON_EINT;
        return -1;
      }
      token = pathval_lex(selector);
      if (token == -1)
        return -1;
      if (token != ']') {
        selector->errcode = JSON_ERBRAK;
        return -1;
      }
      /* get the indexed value */
      if ((*dst)->type != JSON_VAL_ARR) {
        selector->errcode = JSON_EINDEXTYPE;
        return -1;
      }
      if (selector->token_idx >= (*dst)->u.arr->len) {
        selector->errcode = JSON_EBADIDX;
        return -1;
      }
      *dst = &(*dst)->u.arr->vals[selector->token_idx];
    } else {
      selector->errcode = JSON_EDOTLBRAK;
      return -1;
    }
    token = pathval_lex(selector);
    if (token == -1)
      return -1;
  } while (token != TK_EOF);

  return 0;
}

/* }=========================================================================
 */
