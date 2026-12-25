/* test_build_and_print.c -- test JSON implementation. */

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

void addcstrpair(JsonObject *obj, JsonStab *stab, JsonMem *mem, const char *key,
                 const char *val, JsonValType stype, JsonBool unifyfields) {
  if (json_addcstrpair(obj, stab, mem, key, val, stype, unifyfields))
    panic(1, "out of memory");
}

int main(void) {
  JsonBool unifyfields = JSON_TRUE;

  JsonMem mem;
  JsonSt stout;
  JsonValue *val;
  JsonStab stab;

  JsonValue petnames_val;
  JsonValue *tmpval;

  json_initmem(&mem);
  json_stfopen(&stout, stdout);

  /* init stab for the thread */
  if (json_initstab(&stab, &mem, JSON_INIT_STAB_SIZE) != 0)
    panic(1, "not enough memory for string hash table");

  fprintf(stderr, "creating JSON...\n");

  fail_if_nomem(val = json_newvalue(&mem));
  val->type = JSON_VAL_OBJ;
  val->u.obj = json_newobject(&mem, JSON_TRUE);
  fail_if_nomem(val->u.obj);
  addcstrpair(val->u.obj, &stab, &mem, "name", "bob", JSON_VAL_STR,
              unifyfields);
  addcstrpair(
      val->u.obj, &stab, &mem, "ikey",
      "1232132131239213123213123213123123121231132", /* just huge number */
      JSON_VAL_INT, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "birthday", "1987-03-23", JSON_VAL_STR,
              unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "a", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "b", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "b", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "b", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "b", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "c", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "d", "foo", JSON_VAL_STR, unifyfields);
  addcstrpair(val->u.obj, &stab, &mem, "e", "foo", JSON_VAL_STR, unifyfields);

  petnames_val.type = JSON_VAL_ARR;
  fail_if_nomem(petnames_val.u.arr = json_newarray(&mem, JSON_TRUE));

  fail_if_nomem(tmpval = json_arraynewval(petnames_val.u.arr, &mem));
  tmpval->type = JSON_VAL_STR;
  tmpval->u.s = json_stabget_cstr(&stab, &mem, "first");

  fail_if_nomem(tmpval = json_arraynewval(petnames_val.u.arr, &mem));
  tmpval->type = JSON_VAL_STR;
  tmpval->u.s = json_stabget_cstr(&stab, &mem, "second");

  fail_if_nomem(tmpval = json_arraynewval(petnames_val.u.arr, &mem));
  tmpval->type = JSON_VAL_STR;
  tmpval->u.s = json_stabget_cstr(&stab, &mem, "third");

  if (json_objectaddpair_cstr(val->u.obj, &stab, &mem, "petnames",
                              &petnames_val, unifyfields) != 0)
    panic(1, "out of memory");

  fprintf(stderr, "printing JSON...\n");
  json_printval(&stout, val, 0, "  ", 0);

  fprintf(stderr, "freeing resources...\n");
  json_freevalue(val, &mem);
  json_freestab(&stab, &mem);

  return 0;
}
