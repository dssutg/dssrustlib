/* test_pathselector.c -- test implementation of JSON path selector. */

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

#include "./json.h"

void panic(int err, const char *fmt, ...) {
  va_list ap;
  va_start(ap, fmt);
  vfprintf(stderr, fmt, ap);
  va_end(ap);
  putc('\n', stderr);
  exit(err);
}

void fail_if_nomem(const void *p) {
  if (p == NULL)
    panic(1, "out of memory");
}

int main(void) {
  JsonParser parser;
  JsonMem mem;
  JsonSt st, stout;
  JsonValue *val, *selectedval;
  JsonStab stab;
  JsonSelector selector;
  FILE *fin;

  fin = fopen("hard.json", "rb");
  if (fin == NULL)
    panic(1, "can't open tests/hard.json");

  json_initmem(&mem);
  json_stfopen(&st, fin);
  json_stfopen(&stout, stdout);

  /* init stab for the thread */
  if (json_initstab(&stab, &mem, JSON_INIT_STAB_SIZE) != 0)
    panic(1, "not enough memory for string hash table");
  if (json_initparser(&parser, &mem, &st, &stab) != 0)
    panic(1, "not enough memory for JSON parser");
  if (json_initselector(&selector, &mem, &stab, 256) != 0)
    panic(1, "not enough memory for path selector");

  fprintf(stderr, "parsing JSON...\n");
  val = json_parse(&parser, 0 | JSON_PARSER_OPTCOMMA | JSON_PARSER_USEREPCHR |
                                JSON_PARSER_COMMENTS);
  if (parser.errcode != JSON_OK) {
    panic(1, "JSON parser got an error: %s near line %lu, column %lu",
          json_strerror(parser.errcode), parser.errlineno, parser.errcolno);
  }
  if (val == NULL)
    fprintf(stderr, "parser returned NULL value\n");

  fprintf(stderr, "selecting ...\n");

  /*
   * if (json_pathval(&selector, &selectedval, val,
   *                  ".'пр'[20][0][1].'hello'.'by'[23].'a'[12][2].'hello\\nworld'"
   *                  ".just.a.test[0]") != 0)
   *   fprintf(stderr, "pathval error: %s\n",
   * json_strerror(selector.errcode));
   */

  if (json_pathval(&selector, &selectedval, val, "[0].titles[0]") != 0)
    panic(1, "pathval error: %s", json_strerror(selector.errcode));

  json_printval(&stout, selectedval, 0, "  ", 0);

  fprintf(stderr, "freeing resources...\n");
  json_freevalue(val, &mem);
  json_freeparser(&parser);
  json_freestab(&stab, &mem);

  return 0;
}
