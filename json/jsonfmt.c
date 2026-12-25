/* jsonfmt.c -- fast one-pass JSON formatter. */

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

#include <ctype.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "utf8.h"

enum { LEOF = 128, LWORD, LSTR, LERR };

int f_restricted_colons;
int f_no_extra_closing_braces;
int f_no_comments; /* comments not allowed */
int f_restricted_strings;
int f_very_restricted_commas; /* all restrictions on commas */
int f_restricted_commas;      /* only optional commas */
int f_print_escctrl;          /* escape ascii control characters */
int f_print_escnascii;        /* escape all non-ascii characters */
int f_print_escupper;         /* escape with uppercase hex digits */
int token;
utf8rune peekrune = UTF8_EOFRUNE;
const char *indent = "\t";
unsigned long level;
unsigned long colno;
unsigned long lexcolno;
unsigned long lexlineno;
unsigned long lineno;
unsigned char *lexbuf; /* not \0-terminated */
size_t lenlexbuf;
size_t sizelexbuf = 4096;
unsigned long bracelvl; /* overflow check */
unsigned long braklvl;  /* overflow check */

void syntaxerror(int atlexpos, const char *fmt, ...) {
  unsigned long col, line;
  va_list ap;

  if (atlexpos) {
    col = lexcolno;
    line = lexlineno;
  } else {
    col = colno;
    line = lineno;
  }
  if (line == 0)
    line = 1;
  if (col == 0)
    col = 1;
  fprintf(stderr, "jsonfmt:%lu:%lu: ", line, col);
  va_start(ap, fmt);
  vfprintf(stderr, fmt, ap);
  va_end(ap);
  exit(1);
}

utf8rune getruneaux(void) {
  utf8rune rune;

  if (peekrune == UTF8_EOFRUNE) {
    rune = utf8fpgetrune(stdin);
    if (rune == UTF8_BADRUNE)
      syntaxerror(0, "bad rune\n");
  } else {
    rune = peekrune;
    peekrune = UTF8_EOFRUNE;
  }
  return rune;
}

/* cancel ONLY one rune. EOF is ignored */
void ungetrune(utf8rune rune) {
  if (rune != UTF8_EOFRUNE)
    peekrune = rune;
}

utf8rune getrune(void) {
  utf8rune c;

  c = getruneaux();
  if (c == '\n')
    goto newline;
  if (c == '\r') {
    c = getruneaux();
    if (c == '\n') /* CRLF */
      goto newline;
    /* just \r */
    ungetrune(c);
    goto newline;
  }
  if (utf8_rune_isnewline(c))
    goto newline;
  colno++;
  return c; /* not newline */
newline:
  lineno++;
  colno = 0;
  return '\n';
}

void printindent(void) {
  if (indent != NULL) {
    unsigned long i;

    for (i = 0; i < level; i++)
      fputs(indent, stdout);
  }
}

void printutf16esc(utf8rune rune) {
  const char *fmt;
  char buf[6 + 6 + 1]; /* +1 for \0 */
  utf8u16 buf_utf16[UTF8_NCHBUF16];
  int n;

  if (f_print_escupper)
    fmt = "\\u%.4X";
  else
    fmt = "\\u%.4x";
  n = utf8rune2utf16(buf_utf16, rune);
  sprintf(buf, fmt, buf_utf16[0] & 0xFFFF);
  if (n == 2)
    sprintf(buf + 6, fmt, buf_utf16[1] & 0xFFFF);
  fputs(buf, stdout);
}

void printstr(void) {
  size_t i;

  for (i = 0; i < lenlexbuf; i++) {
    if (lexbuf[i] == '\\' || lexbuf[i] == '"') {
      putchar('\\');
      putchar(lexbuf[i]);
      continue;
    }
    if (f_print_escnascii && (lexbuf[i] & 0x80)) {
      /* escape non-ASCII using UTF-16 */
      int clen;
      char *end;
      utf8rune rune;

      rune = utf8getrune(&lexbuf[i], &end);
      clen = (int)(end - (char *)&lexbuf[i]);
      printutf16esc(rune);
      /* skip UTF-8 octets of this rune */
      i += clen - 1;
    } else if (f_print_escctrl && (lexbuf[i] < 32 || lexbuf[i] == 127)) {
      /* escape control character */
      switch (lexbuf[i]) {
      case '\n':
        printf("\\n");
        break;
      case '\t':
        printf("\\t");
        break;
      case '\b':
        printf("\\b");
        break;
      case '\r':
        printf("\\r");
        break;
      case '\f':
        printf("\\f");
        break;
      case '\a':
        printf("\\a");
        break;
      case '\v':
        printf("\\v");
        break;
      case '\033':
        printf("\\e");
        break;
      default:
        if (f_print_escupper)
          printf("\\x%.2X", (unsigned char)lexbuf[i] & 0xFF);
        else
          printf("\\x%.2x", (unsigned char)lexbuf[i] & 0xFF);
        break;
      }
    } else
      putchar(lexbuf[i]); /* print UTF-8 octet */
  }
}

void *growlexbuf(size_t nelemadd) {
  size_t mincap, dblcap, cap;
  void *newp;

  cap = sizelexbuf;
  /* if new length doesn't fit in size_t */
  if (lenlexbuf > (size_t)-1 - nelemadd)
    goto nomem;
  /* if current capacity is enough, don't reallocate memory */
  if (lenlexbuf + nelemadd <= cap)
    return lexbuf;
  /* if new minimum vector capacity doesn't fit in size_t */
  if (cap > (size_t)-1 - nelemadd)
    goto nomem;
  mincap = cap + nelemadd;
  if (cap > (size_t)-1 / 2) /* can't double because of overflow */
    cap = mincap;
  else {
    /* take minimum capacity if double capacity is not enough */
    dblcap = cap * 2;
    if (dblcap < mincap)
      cap = mincap;
    else
      cap = dblcap;
  }
  /* if new capacity in bytes doesn't fit in size_t */
  newp = realloc(lexbuf, cap);
  if (newp == NULL)
    goto nomem;
  sizelexbuf = cap;
  return newp;
nomem:
  fprintf(stderr, "jsonfmt: no memory\n");
  exit(1);
  return NULL;
}

void addc(utf8rune c) {
  char cbuf[UTF8_NCHBUF]; /* not \0-terminated */
  int i, clen;

  clen = utf8fromrune(cbuf, c);
  lexbuf = growlexbuf(clen);
  for (i = 0; i < clen; i++) {
    lexbuf[lenlexbuf] = cbuf[i];
    lenlexbuf++;
  }
}

int readfraction(int musthavedigits, utf8rune first) {
  utf8rune c;

  c = first;
  if (c == '.') {
    addc(c);
    c = getrune();
    if (c >= '0' && c <= '9') {
      for (;;) {
        addc(c);
        c = getrune();
        if (c < '0' || c > '9')
          break;
      }
    } else if (musthavedigits) /* no digits but must-have */
      syntaxerror(0, "expected decimal digit\n");
  }
  if (c == 'e' || c == 'E') {
    addc('e');
    c = getrune();
    if (c == '+')
      c = getrune();
    else if (c == '-') {
      addc(c);
      c = getrune();
    }
    if (c < '0' || c > '9')
      syntaxerror(0, "expected decimal digit\n");
    for (;;) {
      addc(c);
      c = getrune();
      if (c < '0' || c > '9')
        break;
    }
  }
  ungetrune(c);
  return 0;
}

int readnum(utf8rune first) {
  utf8rune c;
  int ret, digitval;

  c = first;
  lenlexbuf = 0;
  if (c == '+')
    c = getrune();
  else if (c == '-') {
    addc(c);
    c = getrune();
  }
  if (c == '.') {
    ret = readfraction(1, c);
    if (ret == -1)
      return -1;
    return LWORD;
  }
  if (c == '0') {
    ret = 1;
    c = getrune();
    switch (c) {
    case 'x':
    case 'X': /* hex */
      c = getrune();
      digitval = utf8_ascii_xdig2bin(c);
      if (digitval == -1)
        syntaxerror(0, "expected hex digit after 0x or 0X\n");
      addc('0');
      addc('x');
      for (;;) {
        if (digitval < 10)
          addc(digitval + '0');
        else if (digitval < 16)
          addc(digitval - 10 + 'a');
        c = getrune();
        digitval = utf8_ascii_xdig2bin(c);
        if (digitval == -1)
          break;
      }
      ungetrune(c);
      break;
    case 'b':
    case 'B': /* bin */
      c = getrune();
      if (c != '0' && c != '1')
        syntaxerror(0, "expected binary digit after 0b or 0B\n");
      addc('0');
      addc('b');
      do
        addc(c);
      while ((c = getrune()) == '0' || c == '1');
      ungetrune(c);
      break;
    case '0':
    case '1':
    case '2':
    case '3':
    case '4':
    case '5':
    case '6':
    case '7': /* oct */
      addc('0');
      do
        addc(c);
      while ((c = getrune()) >= '0' && c <= '7');
      ungetrune(c);
      break;
    default: /* float or zero */
      ret = 0;
      ungetrune(c);
      c = '0';
      break;
    }
    if (ret == 1) /* hex or oct */
      return LWORD;
    else if (ret == -1) /* error */
      return -1;
    /* just zero or floating point */
  }
  if (c >= '0' && c <= '9') {
    do
      addc(c);
    while ((c = getrune()) >= '0' && c <= '9');
  }
  if (c != '.' && c != 'e' && c != 'E') {
    ungetrune(c);
    return LWORD;
  }
  if (readfraction(0, c) == -1)
    return -1;
  return LWORD;
}

utf8rune readxdigits(int ndigits) {
  utf8rune c, val;
  int i, digitval;

  val = 0;
  for (i = 0; i < ndigits; i++) {
    c = getrune();
    digitval = utf8_ascii_xdig2bin(c);
    if (digitval == -1)
      syntaxerror(0, "expected hex digit after \\x\n");
    val = (val << 4) | digitval;
  }
  return val;
}

int readstr(utf8rune startch) {
  utf8rune c, c1;

  for (lenlexbuf = 0;;) {
    c = getrune();
    if (c == startch)
      break;
    if (c == UTF8_EOFRUNE)
      syntaxerror(0, "eof in string\n");
    if (c != '\\') {
      addc(c);
      continue;
    }
    c = getrune();
    switch (c) {
    case 'n':
      addc('\n');
      break;
    case 't':
      addc('\t');
      break;
    case 'b':
      addc('\b');
      break;
    case 'r':
      addc('\r');
      break;
    case 'f':
      addc('\f');
      break;
    case 'a':
      addc('\a');
      break;
    case 'v':
      addc('\v');
      break;
    case 'e':
      addc('\033');
      break;
    case 'x':
      addc(readxdigits(2));
      break;
    case 'u':
      c = readxdigits(4);
      if (UTF8_LOW_SURROGATE <= c && c <= UTF8_HIGH_SURROGATE) {
        if (getrune() != '\\' || getrune() != 'u')
          syntaxerror(0, "invalid \\uXXXX\\uXXXX\n");
        c1 = readxdigits(4);
        c = (c - UTF8_LOW_SURROGATE) << 10;
        c |= c1 - (UTF8_LOW_SURROGATE + 0x3FF + 1);
        c += 0x10000;
      }
      if (!utf8validrune(c))
        syntaxerror(0, "invalid code point in escape\n");
      addc(c);
      break;
    case UTF8_EOFRUNE:
      syntaxerror(0, "eof in string\n");
      break;
    default:
      addc(c);
      break;
    }
  }
  return LSTR;
}

int lex(void) {
  utf8rune c;
again:
  /* skip whitespace */
  while ((c = getrune()) != UTF8_EOFRUNE) {
    if (c == '\0')
      continue;
    if (!utf8_rune_isspace(c))
      break;
  }
  lexlineno = lineno;
  lexcolno = colno;
  if (isalpha(c) || c == '_') {
    lenlexbuf = 0;
    for (;;) {
      addc(c);
      c = getrune();
      if (c < 0 || c > 127 || !utf8_ascii_islalnum(c)) {
        ungetrune(c);
        if (lenlexbuf == 4) {
          if (memcmp("true", lexbuf, 4) == 0)
            return LWORD;
          else if (memcmp("null", lexbuf, 4) == 0)
            return LWORD;
        } else if (lenlexbuf == 5 && memcmp("false", lexbuf, 5) == 0)
          return LWORD;
        return LSTR;
      }
    }
  }
  switch (c) {
  case UTF8_EOFRUNE:
    return LEOF;
  case '{':
    if (f_no_extra_closing_braces)
      return c;
    if (bracelvl + 1 <= bracelvl) /* overflow */
      syntaxerror(0, "too many nested objects\n");
    bracelvl++;
    return c;
  case '}':
    if (f_no_extra_closing_braces)
      return c;
    if (bracelvl == 0) /* extra `}' */
      goto again;      /* ignore */
    bracelvl--;
    return c;
  case '[':
    if (f_no_extra_closing_braces)
      return c;
    if (braklvl + 1 <= braklvl) /* overflow */
      syntaxerror(0, "too many nested arrays\n");
    braklvl++;
    return c;
  case ']':
    if (f_no_extra_closing_braces)
      return c;
    if (braklvl == 0) /* extra `]' */
      goto again;     /* ignore */
    braklvl--;
    return c;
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
  case '-':
    return readnum(c);
  case '"': /* string */
    return readstr(c);
  case '\'': /* string */
    if (f_restricted_strings)
      syntaxerror(0, "single-quoted strings not allowed\n");
    return readstr(c);
  case '#': /* #-like comment */
    if (f_no_comments)
      syntaxerror(0, "comments not allowed\n");
    goto single_line_comment;
  case '/':
    if (f_no_comments)
      syntaxerror(0, "comments not allowed\n");
    c = getrune();
    if (c == '/') { /* //-like comment */
    single_line_comment:
      for (;;) {
        c = getrune();
        if (c == UTF8_EOFRUNE || utf8_rune_isnewline(c))
          goto again;
      }
    } else if (c == '*') { /*-like comment */
      for (;;) {
        c = getrune();
        if (c == '*') {
          do
            ; /* skip '*' */
          while ((c = getrune()) == '*');
          if (c == '/')
            goto again;
        }
        if (c == UTF8_EOFRUNE)
          syntaxerror(0, "unexpected EOF in /*-like comment\n");
      }
    } else { /* not a comment */
      ungetrune(c);
      return '/';
    }
  default:
    if (c > 127) /* not ascii */
      return LERR;
    return c;
  }
}

int list_sep(int closing_token) {
  if (f_very_restricted_commas || f_restricted_commas) {
    if (token != ',')
      return 0;
  } else {
    if (token == closing_token)
      return 0;
  }
  if (token == ',') {
    token = lex();
    if (!f_very_restricted_commas && token == closing_token)
      return 0; /* optional comma */
  }
  return 1;
}

void parse(void) {
  switch (token) {
  case LWORD:
    printstr();
    token = lex();
    break;
  case LSTR:
    putchar('"');
    printstr();
    putchar('"');
    token = lex();
    break;
  case '{':
    putchar('{');
    token = lex();
    if (token == '}') /* empty object */
      token = lex();
    else { /* not empty object */
      if (indent != NULL)
        putchar('\n');
      level++;
      for (;;) {
        if (token != LSTR)
          syntaxerror(1, "expected string\n");
        printindent();
        putchar('"');
        printstr();
        putchar('"');
        putchar(':');
        if (indent != NULL)
          putchar(' ');
        token = lex(); /* skip string */
        if (token == ':')
          token = lex();
        else if (f_restricted_colons)
          syntaxerror(1, "expected colon\n");
        parse();
        if (!list_sep('}'))
          break;
        putchar(',');
        if (indent != NULL)
          putchar('\n');
      }
      level--;
      if (token != '}')
        syntaxerror(1, "expected }\n");
      token = lex();
      if (indent != NULL)
        putchar('\n');
      printindent();
    }
    putchar('}');
    break;
  case '[':
    putchar('[');
    token = lex();
    if (token == ']') /* empty array */
      token = lex();
    else { /* not empty array */
      if (indent != NULL)
        putchar('\n');
      level++;
      printindent();
      parse();
      while (list_sep(']')) {
        putchar(',');
        if (indent != NULL)
          putchar('\n');
        printindent();
        parse();
      }
      if (indent != NULL)
        putchar('\n');
      level--;
      if (token != ']')
        syntaxerror(1, "expected ]\n");
      token = lex();
      printindent();
    }
    putchar(']');
    break;
  default:
    syntaxerror(1, "expected value\n");
    break;
  }
}

int main(int argc, char *argv[]) {
  int i;

  for (i = 1; i < argc; i++) {
    if (strcmp(argv[i], "-i") == 0) {
      i++;
      if (i == argc) {
        fprintf(stderr, "jsonfmt: missing argument for %s\n", argv[i - 1]);
        exit(1);
      }
      indent = argv[i];
    } else if (strcmp(argv[i], "-c") == 0)
      indent = NULL;
    else if (strcmp(argv[i], "-e") == 0)
      f_print_escctrl = 1;
    else if (strcmp(argv[i], "-a") == 0)
      f_print_escnascii = 1;
    else if (strcmp(argv[i], "-u") == 0)
      f_print_escupper = 1;
    else if (strcmp(argv[i], "-sc") == 0)
      f_restricted_commas = 1;
    else if (strcmp(argv[i], "-sC") == 0)
      f_very_restricted_commas = 1;
    else if (strcmp(argv[i], "-ss") == 0)
      f_restricted_strings = 1;
    else if (strcmp(argv[i], "-sm") == 0)
      f_no_comments = 1;
    else if (strcmp(argv[i], "-sb") == 0)
      f_no_extra_closing_braces = 1;
    else if (strcmp(argv[i], "-sn") == 0)
      f_restricted_colons = 1;
    else {
      fprintf(stderr, "jsonfmt: unknown flag %s\n", argv[i]);
      exit(2);
    }
  }
  lexbuf = calloc(sizelexbuf, sizeof(lexbuf[0]));
  if (lexbuf == NULL) {
    fprintf(stderr, "jsonfmt: no memory\n");
    exit(1);
  }
  token = lex();
  while (token != LEOF) {
    parse();
    if (indent != NULL)
      putchar('\n');
  }
  return 0;
}
