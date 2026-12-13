// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// endpoints — what Cyclone DDS holds for the remote writers and readers of a
// topic: their HISTORY, RELIABILITY and the TypeInformation Cyclone decoded
// from their SEDP announcements (DCPSPublication, DCPSSubscription,
// dds_builtintopic_get_endpoint_type_info), and on request the TypeObjects
// Cyclone fetched for it over TypeLookup and read (dds_get_typeobj, printed
// by Cyclone's dyntypelib). The second mode decodes a TypeInformation given
// in hex with Cyclone's own decoder (ddsi_typeinfo_deser), the octets of a
// PID_TYPE_INFORMATION (pcap_typeinfo.py prints them from a capture).
//
//   endpoints listen -d <domain> [-t <topic>] [--secs <n>] [--types]
//   endpoints deser <hex>
//
// Output: one line per endpoint,
//   ENDPOINT writer|reader <guid> topic=<t> type=<n> history=KEEP_ALL|KEEP_LAST:<depth>
//     reliability=RELIABLE|BEST_EFFORT typeinfo=<M=... deps=[...] C=... deps=[...]>|absent
// then with --types `TYPEOBJ <side> <id> ok|failed (<retcode>)` per identifier
// and Cyclone's rendering of the type (dyntypelib), `TYPES ok|failed`.
// `deser`: `DESER ok <typeinfo>` or `DESER failed`. Exit code 0; 1 on a
// failed decode or lookup; 2 on usage.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "dds/dds.h"
#include "dds/ddsi/ddsi_typelib.h"
#include "dds/ddsi/ddsi_xt_typeinfo.h"
#include "dyntypelib.h"

/* The layout of struct ddsi_typeinfo (11.1.0 src/core/ddsi/src/ddsi__xt_impl.h). */
struct typeinfo_view {
  DDS_XTypes_TypeInformation x;
};

static void print_id (const DDS_XTypes_TypeIdentifier *id)
{
  switch (id->_d)
  {
    case DDS_XTypes_EK_MINIMAL:
    case DDS_XTypes_EK_COMPLETE:
      printf ("hash:");
      for (int i = 0; i < 14; i++)
        printf ("%02x", id->_u.equivalence_hash[i]);
      break;
    case DDS_XTypes_TI_STRONGLY_CONNECTED_COMPONENT: {
      const DDS_XTypes_StronglyConnectedComponentId *s = &id->_u.sc_component_id;
      printf ("scc:");
      for (int i = 0; i < 4; i++)
        printf ("%02x", s->sc_component_id._u.hash[i]);
      printf (":%d:%d", (int) s->scc_length, (int) s->scc_index);
      break;
    }
    default:
      printf ("kind:0x%02x", id->_d);
  }
}

static void print_side (const char *name, const DDS_XTypes_TypeIdentifierWithDependencies *side)
{
  printf ("%s=", name);
  print_id (&side->typeid_with_size.type_id);
  printf ("(%u) count=%d deps=[", (unsigned) side->typeid_with_size.typeobject_serialized_size,
          (int) side->dependent_typeid_count);
  for (uint32_t i = 0; i < side->dependent_typeids._length; i++)
  {
    if (i)
      printf (",");
    print_id (&side->dependent_typeids._buffer[i].type_id);
    printf ("(%u)", (unsigned) side->dependent_typeids._buffer[i].typeobject_serialized_size);
  }
  printf ("]");
}

static void print_typeinfo (const dds_typeinfo_t *ti)
{
  const struct typeinfo_view *v = (const struct typeinfo_view *) ti;
  print_side ("M", &v->x.minimal);
  printf (" ");
  print_side ("C", &v->x.complete);
}

static void print_guid (const dds_guid_t *g)
{
  for (int i = 0; i < 16; i++)
    printf ("%02x", g->v[i]);
}

static int hexval (int c)
{
  if (c >= '0' && c <= '9') return c - '0';
  if (c >= 'a' && c <= 'f') return c - 'a' + 10;
  if (c >= 'A' && c <= 'F') return c - 'A' + 10;
  return -1;
}

static int deser (const char *hex)
{
  size_t n = strlen (hex) / 2;
  unsigned char *buf = malloc (n ? n : 1);
  for (size_t i = 0; i < n; i++)
  {
    int hi = hexval (hex[2 * i]), lo = hexval (hex[2 * i + 1]);
    if (hi < 0 || lo < 0)
    {
      fprintf (stderr, "not hex at %zu\n", 2 * i);
      free (buf);
      return 2;
    }
    buf[i] = (unsigned char) (hi * 16 + lo);
  }
  ddsi_typeinfo_t *ti = ddsi_typeinfo_deser (buf, (uint32_t) n);
  free (buf);
  if (ti == NULL)
  {
    printf ("DESER failed (%zu octets)\n", n);
    return 1;
  }
  printf ("DESER ok (%zu octets) ", n);
  print_typeinfo (ti);
  printf ("\n");
  ddsi_typeinfo_free (ti);
  return 0;
}

#define MAX_SEEN 64

struct seen {
  dds_guid_t guid[MAX_SEEN];
  int n;
};

static bool first_time (struct seen *s, const dds_guid_t *g)
{
  for (int i = 0; i < s->n; i++)
    if (memcmp (&s->guid[i], g, sizeof (*g)) == 0)
      return false;
  if (s->n < MAX_SEEN)
    s->guid[s->n++] = *g;
  return true;
}

/* Fetches one identifier's TypeObject over TypeLookup (Cyclone decodes it). */
static bool fetch (dds_entity_t dp, const char *side, const DDS_XTypes_TypeIdentifier *id)
{
  if (id->_d != DDS_XTypes_EK_MINIMAL && id->_d != DDS_XTypes_EK_COMPLETE)
    return true;
  dds_typeobj_t *to = NULL;
  dds_return_t rc = dds_get_typeobj (dp, (const dds_typeid_t *) id, DDS_SECS (5), &to);
  printf ("TYPEOBJ %s ", side);
  print_id (id);
  if (rc < 0)
  {
    printf (" failed (%s)\n", dds_strretcode (rc));
    return false;
  }
  printf (" ok\n");
  dds_free_typeobj (to);
  return true;
}

static bool fetch_side (dds_entity_t dp, const char *side, const DDS_XTypes_TypeIdentifierWithDependencies *s)
{
  bool ok = fetch (dp, side, &s->typeid_with_size.type_id);
  for (uint32_t i = 0; i < s->dependent_typeids._length; i++)
    ok = fetch (dp, side, &s->dependent_typeids._buffer[i].type_id) && ok;
  return ok;
}

static bool types_of (dds_entity_t dp, const dds_typeinfo_t *ti)
{
  const struct typeinfo_view *v = (const struct typeinfo_view *) ti;
  bool ok = fetch_side (dp, "M", &v->x.minimal);
  ok = fetch_side (dp, "C", &v->x.complete) && ok;
  struct dyntypelib *dtl = dtl_new (dp);
  dtl_set_print_types (dtl, true);
  struct dyntypelib_error err = { "" };
  const DDS_XTypes_TypeObject *to = NULL;
  dds_return_t rc = dtl_add_typeid (dtl, ti, &to, &err);
  printf ("\nTYPES %s%s%s\n", (rc == DDS_RETCODE_OK && ok) ? "ok" : "failed", err.errmsg[0] ? ": " : "", err.errmsg);
  dtl_free (dtl);
  return rc == DDS_RETCODE_OK && ok;
}

static int listen_endpoints (dds_domainid_t domain, const char *topic, int secs, bool types)
{
  dds_entity_t dp = dds_create_participant (domain, NULL, NULL);
  if (dp < 0)
  {
    fprintf (stderr, "dds_create_participant: %s\n", dds_strretcode (dp));
    return 1;
  }
  dds_entity_t readers[2] = {
    dds_create_reader (dp, DDS_BUILTIN_TOPIC_DCPSPUBLICATION, NULL, NULL),
    dds_create_reader (dp, DDS_BUILTIN_TOPIC_DCPSSUBSCRIPTION, NULL, NULL)
  };
  const char *kinds[2] = { "writer", "reader" };
  struct seen seen = { .n = 0 };
  int failed = 0;
  dds_time_t end = dds_time () + DDS_SECS (secs);
  printf ("listening on domain %d for %d s, topic %s\n", (int) domain, secs, topic ? topic : "(any)");
  fflush (stdout);
  while (dds_time () < end)
  {
    for (int k = 0; k < 2; k++)
    {
      void *samples[16] = { NULL };
      dds_sample_info_t infos[16];
      dds_return_t n = dds_take (readers[k], samples, infos, 16, 16);
      for (dds_return_t i = 0; i < n; i++)
      {
        if (!infos[i].valid_data)
          continue;
        dds_builtintopic_endpoint_t *ep = samples[i];
        if (topic && strcmp (ep->topic_name, topic) != 0)
          continue;
        if (strncmp (ep->topic_name, "DCPS", 4) == 0)
          continue;
        if (!first_time (&seen, &ep->key))
          continue;
        printf ("ENDPOINT %s ", kinds[k]);
        print_guid (&ep->key);
        printf (" topic=%s type=%s", ep->topic_name, ep->type_name);
        dds_history_kind_t hk;
        int32_t depth;
        if (dds_qget_history (ep->qos, &hk, &depth))
        {
          if (hk == DDS_HISTORY_KEEP_ALL)
            printf (" history=KEEP_ALL:%d", (int) depth);
          else
            printf (" history=KEEP_LAST:%d", (int) depth);
        }
        else
          printf (" history=unset");
        dds_reliability_kind_t rk;
        dds_duration_t mbt;
        if (dds_qget_reliability (ep->qos, &rk, &mbt))
          printf (" reliability=%s:%lld", rk == DDS_RELIABILITY_RELIABLE ? "RELIABLE" : "BEST_EFFORT", (long long) mbt);
        const dds_typeinfo_t *ti = NULL;
        if (dds_builtintopic_get_endpoint_type_info (ep, &ti) == DDS_RETCODE_OK && ti != NULL)
        {
          printf (" typeinfo=");
          print_typeinfo (ti);
          printf ("\n");
          if (types && !types_of (dp, ti))
            failed = 1;
        }
        else
          printf (" typeinfo=absent\n");
        fflush (stdout);
      }
      if (n > 0)
        dds_return_loan (readers[k], samples, n);
    }
    dds_sleepfor (DDS_MSECS (100));
  }
  printf ("endpoints seen: %d\n", seen.n);
  dds_delete (dp);
  return failed;
}

int main (int argc, char **argv)
{
  if (argc == 3 && strcmp (argv[1], "deser") == 0)
    return deser (argv[2]);
  if (argc >= 2 && strcmp (argv[1], "listen") == 0)
  {
    dds_domainid_t domain = 0;
    const char *topic = NULL;
    int secs = 20;
    bool types = false;
    for (int i = 2; i < argc; i++)
    {
      if (strcmp (argv[i], "-d") == 0 && i + 1 < argc)
        domain = (dds_domainid_t) atoi (argv[++i]);
      else if (strcmp (argv[i], "-t") == 0 && i + 1 < argc)
        topic = argv[++i];
      else if (strcmp (argv[i], "--secs") == 0 && i + 1 < argc)
        secs = atoi (argv[++i]);
      else if (strcmp (argv[i], "--types") == 0)
        types = true;
      else
      {
        fprintf (stderr, "unknown %s\n", argv[i]);
        return 2;
      }
    }
    return listen_endpoints (domain, topic, secs, types);
  }
  fprintf (stderr, "usage: endpoints listen -d <domain> [-t <topic>] [--secs <n>] [--types]\n"
                   "       endpoints deser <hex>\n");
  return 2;
}
