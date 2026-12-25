/* test.c -- test JSON implementation. */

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

#include "json.h"

void panic(int err, const char *fmt, ...) {
  va_list ap;
  va_start(ap, fmt);
  vfprintf(stderr, fmt, ap);
  va_end(ap);
  putc('\n', stderr);
  exit(err);
}

int main(void) {
  JsonParser parser;
  JsonMem mem;
  JsonSt st, stout;
  JsonValue *val;
  JsonStab stab;

  json_initmem(&mem);
  json_stfopen(&st, stdin);
  json_stfopen(&stout, stdout);

  /* init stab for the thread */
  if (json_initstab(&stab, &mem, JSON_INIT_STAB_SIZE) != 0)
    panic(1, "not enough memory for string hash table");
  if (json_initparser(&parser, &mem, &st, &stab) != 0)
    panic(1, "not enough memory for JSON parser");

  fprintf(stderr, "parsing JSON...\n");
  val = json_parse(&parser, 0 | JSON_PARSER_OPTCOMMA | JSON_PARSER_OPTCOLON |
                                JSON_PARSER_USEREPCHR | JSON_PARSER_COMMENTS |
                                JSON_PARSER_IDENTSTR);
  if (parser.errcode != JSON_OK) {
    panic(1, "JSON parser got an error: %s near line %lu, column %lu",
          json_strerror(parser.errcode), parser.errlineno, parser.errcolno);
  }

  fprintf(stderr, "printing JSON...\n");
  if (val == NULL)
    fprintf(stderr, "parser returned NULL value\n");
  json_printval(&stout, val, 0, "  ",
                JSON_PRINT_ESCCTRL | JSON_PRINT_OPTCOLONS |
                    JSON_PRINT_ARROPTCOMMAS | JSON_PRINT_OBJOPTCOMMAS |
                    JSON_PRINT_ARRNOCOMMAS | JSON_PRINT_OBJNOCOMMAS |
                    JSON_PRINT_OPTIMIZE_STRS
                /*JSON_PRINT_ESCNASCII*/);

  fprintf(stderr, "freeing resources...\n");
  json_freevalue(val, &mem);
  json_freeparser(&parser);
  json_freestab(&stab, &mem);

  return 0;
}
