/* SPDX-License-Identifier: Apache-2.0
 * Copyright 2026 ZeroDDS Contributors
 *
 * The Cyclone DDS peer for a type of the interop corpus, with the type
 * support `idlc` generates for it: the topic descriptor carries `idlc`'s
 * own TypeInformation and TypeObjects (`TYPE_INFO_CDR_*`,
 * `TYPE_MAP_CDR_*`), which is what a recursive type is announced and
 * served with. The C client of the OMG suite (`cyclone.sh`) builds its
 * types at run time and is not that.
 *
 * `cyclone-idl.sh build <case>` substitutes @TYPE@ with the C name of the
 * case's topic type and compiles this against `idlc`'s gen.c, with the
 * statements `wireprobe-fill` writes for the case's values.json (fill.inc)
 * and the ones `wireprobe-dump` writes to print a sample as the canonical
 * JSON (dump.inc, `tools/wireprobe/dumpjson.h`).
 *
 *   peer pub|sub [-d <domain>] [-x 1|2] [-t <topic>] [--secs <n>]
 *
 * The lines `tools/interop-live-peers/table.py` reads:
 *
 *   on_publication_matched() current_count=<n>
 *   on_subscription_matched() current_count=<n>
 *   on_inconsistent_topic() total_count=<n>
 *   WRITE <i>
 *   RECV <i> <the sample as JSON>
 *
 * The statuses are read every 50 ms; the program ends after --secs or on
 * SIGINT, which is how pair.sh stops it.
 */
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "dds/dds.h"
#include "gen.h"
#include "dumpjson.h"

static volatile sig_atomic_t stop = 0;

static void on_signal(int sig) {
    (void)sig;
    stop = 1;
}

static void zd_fill(@TYPE@ *out) {
    @TYPE@ sample;
    memset(&sample, 0, sizeof(sample));
#include "fill.inc"
    *out = sample;
}

/* dump.inc reads a variable named `sample` and declares its helpers as
   nested functions, a GCC extension. */
static void zd_dump(const @TYPE@ *received) {
    const @TYPE@ sample = *received;
#include "dump.inc"
}

static void usage(const char *prog) {
    fprintf(stderr, "usage: %s pub|sub [-d <domain>] [-x 1|2] [-t <topic>] [--secs <n>]\n", prog);
}

int main(int argc, char **argv) {
    if (argc < 2 || (strcmp(argv[1], "pub") != 0 && strcmp(argv[1], "sub") != 0)) {
        usage(argv[0]);
        return 2;
    }
    const bool publish = strcmp(argv[1], "pub") == 0;
    dds_domainid_t domain = 0;
    int version = 2;
    int secs = 15;
    const char *topic_name = "test";
    for (int i = 2; i < argc; i++) {
        if (strcmp(argv[i], "-d") == 0 && i + 1 < argc) {
            domain = (dds_domainid_t)atoi(argv[++i]);
        } else if (strcmp(argv[i], "-x") == 0 && i + 1 < argc) {
            version = atoi(argv[++i]);
        } else if (strcmp(argv[i], "-t") == 0 && i + 1 < argc) {
            topic_name = argv[++i];
        } else if (strcmp(argv[i], "--secs") == 0 && i + 1 < argc) {
            secs = atoi(argv[++i]);
        } else {
            usage(argv[0]);
            return 2;
        }
    }
    signal(SIGINT, on_signal);
    signal(SIGTERM, on_signal);

    dds_entity_t participant = dds_create_participant(domain, NULL, NULL);
    if (participant < 0) {
        fprintf(stderr, "ERROR no participant: %s\n", dds_strretcode(participant));
        return 1;
    }
    dds_data_representation_id_t representation =
        version == 1 ? DDS_DATA_REPRESENTATION_XCDR1 : DDS_DATA_REPRESENTATION_XCDR2;
    dds_qos_t *qos = dds_create_qos();
    dds_qset_reliability(qos, DDS_RELIABILITY_RELIABLE, DDS_SECS(10));
    dds_qset_history(qos, DDS_HISTORY_KEEP_LAST, 10);
    dds_qset_data_representation(qos, 1, &representation);
    dds_entity_t topic = dds_create_topic(participant, &@TYPE@_desc, topic_name, qos, NULL);
    if (topic < 0) {
        fprintf(stderr, "ERROR no topic: %s\n", dds_strretcode(topic));
        return 1;
    }
    printf("Create topic: %s (%s)\n", topic_name, @TYPE@_desc.m_typename);
    dds_entity_t endpoint = publish ? dds_create_writer(participant, topic, qos, NULL)
                                    : dds_create_reader(participant, topic, qos, NULL);
    if (endpoint < 0) {
        fprintf(stderr, "ERROR no %s: %s\n", publish ? "writer" : "reader",
                dds_strretcode(endpoint));
        return 1;
    }
    printf("Create %s for topic: %s\n", publish ? "writer" : "reader", topic_name);
    fflush(stdout);

    @TYPE@ value;
    zd_fill(&value);
    uint32_t matched = 0, inconsistent = 0;
    int written = 0, received = 0;
    const int ticks = secs * 20;
    for (int tick = 0; tick < ticks && !stop; tick++) {
        dds_inconsistent_topic_status_t incons;
        if (dds_get_inconsistent_topic_status(topic, &incons) == 0 && incons.total_count != inconsistent) {
            inconsistent = incons.total_count;
            printf("on_inconsistent_topic() total_count=%u\n", inconsistent);
        }
        if (publish) {
            dds_publication_matched_status_t m;
            if (dds_get_publication_matched_status(endpoint, &m) == 0 && m.current_count != matched) {
                matched = m.current_count;
                printf("on_publication_matched() current_count=%u\n", matched);
            }
            /* A sample every 200 ms once a reader is matched. */
            if (matched > 0 && tick % 4 == 0) {
                dds_return_t rc = dds_write(endpoint, &value);
                if (rc < 0) {
                    printf("ERROR write: %s\n", dds_strretcode(rc));
                } else {
                    printf("WRITE %d\n", written++);
                }
            }
        } else {
            dds_subscription_matched_status_t m;
            if (dds_get_subscription_matched_status(endpoint, &m) == 0 && m.current_count != matched) {
                matched = m.current_count;
                printf("on_subscription_matched() current_count=%u\n", matched);
            }
            void *samples[1] = { NULL };
            dds_sample_info_t info[1];
            dds_return_t n;
            while ((n = dds_take(endpoint, samples, info, 1, 1)) > 0) {
                if (info[0].valid_data) {
                    printf("RECV %d ", received++);
                    zd_dump((const @TYPE@ *)samples[0]);
                }
                dds_return_loan(endpoint, samples, n);
            }
        }
        fflush(stdout);
        dds_sleepfor(DDS_MSECS(50));
    }
    printf("%s matched=%u written=%d received=%d inconsistent=%u\n",
           publish ? "pub" : "sub", matched, written, received, inconsistent);
    dds_delete_qos(qos);
    dds_delete(participant);
    return 0;
}
