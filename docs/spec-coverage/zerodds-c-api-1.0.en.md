# `zerodds-c-api` v1.0 — Spec Coverage

Audit of the vendor spec `docs/specs/zerodds-c-api-1.0.md` against the code in
`crates/zerodds-c-api/`. The generated C header `include/zerodds.h` is the
normative contract document; every requirement is checked item by item with
spec reference, repo path, test path and status.

**Source:** `docs/specs/zerodds-c-api-1.0.md` (ZeroDDS vendor spec).

---

## §1 Architecture

### §1.1 Opaque handle hierarchy + lifetime

**Spec:** §1 — "Every entity is an opaque handle (`zerodds_*`). Lifetime via a
`*_create`/`*_destroy` pair." Hierarchy DPF → DP → {Topic, Publisher,
Subscriber} → {DataWriter, DataReader}.

**Repo:** `crates/zerodds-c-api/src/entities.rs` (opaque structs
`ZeroDdsDomainParticipant`/`ZeroDdsPublisher`/`ZeroDdsSubscriber`/
`ZeroDdsTopic`/`ZeroDdsDataWriter`/`ZeroDdsDataReader`); factory root in
`factory_ffi.rs`. Each type has a `*_create`/`*_delete` pair.

**Tests:** `factory_ffi::tests::capi_1_1_create_and_delete_participant_clean_lifecycle`,
`participant_ffi::tests::capi_1_1_delete_contained_entities_drops_all`.

**Status:** done

### §1.2 Stable wire form (`#[repr(C)]`)

**Spec:** §1 / §3 — "Stable wire form: ABI-stable structs for QoS, SampleInfo,
Status; opaque handles for entity lifecycle."

**Repo:** all QoS, SampleInfo and status structs are `#[repr(C)]` in
`qos_ffi.rs`, `subscriber_ffi.rs`, `publisher_ffi.rs`, `topic_ffi.rs`.

**Tests:** `qos_ffi::tests::capi_1_2_duration_roundtrip`,
`qos_ffi::tests::capi_1_2_dw_qos_default_from_null`.

**Status:** done

---

## §2 Entity hierarchy

### §2.1 DomainParticipantFactory

**Spec:** §2.1 — `get_instance`, `create_participant`, `delete_participant`,
`lookup_participant`, `get`/`set_default_participant_qos`, `get`/`set_qos`.

**Repo:** `crates/zerodds-c-api/src/factory_ffi.rs`
(`zerodds_dpf_get_instance` + `_create_participant`/`_delete_participant`/
`_lookup_participant`/`_get`/`_set_default_participant_qos`/`_get`/`_set_qos`).

**Tests:** `factory_ffi::tests::capi_2_1_factory_singleton_returns_non_null_stable_ptr`,
`capi_1_1_create_and_delete_participant_clean_lifecycle`,
`capi_2_1_delete_with_null_handles_returns_bad_handle`.

**Status:** done

### §2.2 DomainParticipant

**Spec:** §2.2 — create/delete Topic+Publisher+Subscriber+ContentFilteredTopic,
`find_topic`, `get_builtin_subscriber`, `ignore_*`, `get_domain_id`,
`assert_liveliness`, `get_current_time`, `get`/`set_qos`, `default_*_qos`,
`delete_contained_entities`, `get_discovered_*`, `contains_entity`.

**Repo:** `crates/zerodds-c-api/src/participant_ffi.rs` +
`extra_ffi.rs` (QoS round-trip + `contains_entity`) + `builtin_ffi.rs`
(`get_discovered_*`). `zerodds_dp_get_current_time` writes the wall-clock time
via `zerodds_dcps::get_current_time()` into a `zerodds_ZeroDdsTime` out buffer.

**Tests:** `participant_ffi::tests::capi_2_2_create_topic_then_find_then_delete`,
`delete_topic_is_refused_while_a_datawriter_uses_it`,
`delete_topic_is_refused_while_a_datareader_uses_it`,
`delete_topic_is_refused_while_a_content_filtered_topic_uses_it`,
`capi_2_2_domain_id_roundtrip`, `dcps_2_2_2_2_1_32_get_current_time_returns_nonzero`,
`capi_1_1_delete_contained_entities_drops_all`;
`extra_ffi::tests::capi_2_2_dp_get_set_qos_roundtrip_default`;
`builtin_ffi::tests::capi_2_2_discovered_topics_empty_initially`.

**Status:** done

### §2.3 Publisher

**Spec:** §2.3 — `create`/`delete_datawriter`, `lookup_datawriter`,
`suspend`/`resume_publications`, `begin`/`end_coherent_changes`,
`wait_for_acknowledgments`, `get`/`set_qos`, `get`/`set_default_datawriter_qos`,
`copy_from_topic_qos`, `delete_contained_entities`, `get_participant`;
the `qos` argument of `create_datawriter` with NULL, `DATAWRITER_QOS_DEFAULT`
and `DATAWRITER_QOS_USE_TOPIC_QOS` (`zerodds_datawriter_qos_default`,
`zerodds_datawriter_qos_use_topic_qos`, macros
`ZERODDS_DATAWRITER_QOS_DEFAULT`, `ZERODDS_DATAWRITER_QOS_USE_TOPIC_QOS`).

**Repo:** `crates/zerodds-c-api/src/publisher_ffi.rs` + `extra_ffi.rs`
(`pub_copy_from_topic_qos`, QoS conversion);
`crates/zerodds-c-api/src/qos_ffi.rs::{zerodds_datawriter_qos_default, zerodds_datawriter_qos_use_topic_qos, dw_qos_arg}`;
the macros in `crates/zerodds-c-api/include/zerodds.h`.

**Tests:** `publisher_ffi::tests::capi_2_3_create_delete_datawriter_roundtrip`,
`capi_2_3_lookup_datawriter_finds_existing`, `capi_2_3_pub_suspend_resume_clean`,
`capi_2_3_dw_get_topic_publisher_roundtrip`;
`crates/zerodds-c-api/tests/presentation.rs::a_coherent_set_is_taken_whole_once_its_last_end_closes_it`,
`a_writer_created_inside_an_open_set_joins_it`,
`a_group_coherent_set_spans_the_writers_and_holds_them`;
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_5_null_and_the_default_placeholder_follow_endpoint_qos_from_topic`,
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_5_the_placeholders_are_fixed_distinct_addresses`,
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_15_the_placeholders_in_set_qos_and_set_default_qos`,
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_17_copy_from_topic_qos_over_the_default_is_use_topic_qos`.

**Status:** done — the `qos` argument of `zerodds_pub_create_datawriter`,
`_typed`, `_typed_wire` and `zerodds_pub_create_builtin_datawriter` resolves by
the rule of `zerodds-dcps` (`EndpointQosArg::resolve`, DDS 1.4 §2.2.2.4.1.5): a
QoS is taken as it is; NULL and `DATAWRITER_QOS_DEFAULT` are the default the
Publisher holds at the call, with `dcps.endpoint_qos_from_topic` that default
with the Topic QoS copied over it; `DATAWRITER_QOS_USE_TOPIC_QOS` is the latter
under both settings. The placeholders are fixed addresses the call compares.
`zerodds_pub_set_default_datawriter_qos` takes `DATAWRITER_QOS_DEFAULT` as it
takes NULL and refuses `DATAWRITER_QOS_USE_TOPIC_QOS` with
`ZERODDS_BAD_PARAMETER`. `zerodds_pub_copy_from_topic_qos` copies through
`zerodds_dcps::Publisher::copy_from_topic_qos` (§2.2.2.4.1.17): without
TOPIC_DATA, of DATA_REPRESENTATION the first element of the Topic's list, an
empty list being XCDR (XTypes 1.3 §7.6.3.1.1); a placeholder as the target is
`ZERODDS_BAD_PARAMETER`. The test of the setting runs in one child process
without and one with `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`.

### §2.4 Subscriber

**Spec:** §2.4 — `create`/`delete_datareader`, `lookup_datareader`,
`begin`/`end_access`, `get_datareaders`, `notify_datareaders`, `get`/`set_qos`,
`get`/`set_default_datareader_qos`, `copy_from_topic_qos`,
`delete_contained_entities`, `get_participant`; the `qos` argument of
`create_datareader` with NULL, `DATAREADER_QOS_DEFAULT` and
`DATAREADER_QOS_USE_TOPIC_QOS` (`zerodds_datareader_qos_default`,
`zerodds_datareader_qos_use_topic_qos`, macros
`ZERODDS_DATAREADER_QOS_DEFAULT`, `ZERODDS_DATAREADER_QOS_USE_TOPIC_QOS`).

**Repo:** `crates/zerodds-c-api/src/subscriber_ffi.rs` + `extra_ffi.rs`
(`sub_copy_from_topic_qos`, QoS conversion);
`crates/zerodds-c-api/src/qos_ffi.rs::{zerodds_datareader_qos_default, zerodds_datareader_qos_use_topic_qos, dr_qos_arg}`;
the macros in `crates/zerodds-c-api/include/zerodds.h`.

**Tests:** `subscriber_ffi::tests::capi_2_4_create_delete_datareader`,
`capi_2_4_lookup_datareader_finds_existing`;
`crates/zerodds-c-api/tests/presentation.rs::a_group_coherent_set_spans_the_writers_and_holds_them`
(begin_access and end_access);
`crates/zerodds-c-api/src/listener_ffi.rs::tests::notify_datareaders_calls_on_data_available_once_per_change`,
`crates/zerodds-c-api/src/subscriber_ffi.rs::tests::get_datareaders_lists_the_readers_with_samples_in_the_states`,
`sub_get_datareaders_reports_the_total`;
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_5_null_and_the_default_placeholder_follow_endpoint_qos_from_topic`,
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_5_the_placeholders_are_fixed_distinct_addresses`,
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_15_the_placeholders_in_set_qos_and_set_default_qos`,
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_17_copy_from_topic_qos_over_the_default_is_use_topic_qos`.

**Status:** done — `get_datareaders` takes the three state masks and lists a
reader once per sample under GROUP with `ordered_access` (DDS 1.4
§2.2.2.5.2.10); the order is not tested. The `qos` argument of
`zerodds_sub_create_datareader`, `_kind`, `_typed`, `_typed_wire`, `_with_cft`
and `zerodds_sub_create_builtin_datareader` follows the rule of §2.3
(§2.2.2.5.2.5) with the Subscriber's default; on a ContentFilteredTopic the
related Topic's QoS applies. `zerodds_sub_set_default_datareader_qos` takes
`DATAREADER_QOS_DEFAULT` as it takes NULL and refuses
`DATAREADER_QOS_USE_TOPIC_QOS` with `ZERODDS_BAD_PARAMETER`.
`zerodds_sub_copy_from_topic_qos` copies through
`zerodds_dcps::Subscriber::copy_from_topic_qos` (§2.2.2.5.2.17): without
TOPIC_DATA, DATA_REPRESENTATION as the Topic's whole list, an empty list being
XCDR; a placeholder as the target is `ZERODDS_BAD_PARAMETER`.

### §2.5 Topic

**Spec:** §2.5 — `get`/`set_qos`, `get_inconsistent_topic_status`, `get_name`,
`get_type_name`, `get_participant`.

**Repo:** `crates/zerodds-c-api/src/topic_ffi.rs`. `get`/`set_qos` via the
`topic_qos_to_c`/`from_c` round-trip; `get_inconsistent_topic_status` returns
the counter from the DCPS topic (0 unless a type mismatch is active,
spec-conformant).

**Tests:** `topic_ffi::tests::capi_2_5_topic_get_name_and_type_roundtrip`,
`capi_2_5_inconsistent_topic_status_default`.

**Status:** done

### §2.6 DataWriter

**Spec:** §2.6 — `register`/`unregister_instance` (+`_w_timestamp`),
`get_key_value`, `lookup_instance`, `write` (+`_w_timestamp`), `dispose`
(+`_w_timestamp`), `wait_for_acknowledgments`, `assert_liveliness`,
`get`/`set_qos`, 4 status getters, `get_matched_subscriptions(_data)`,
`get_topic`, `get_publisher`, `wait_for_matched`, loan API
(`loan_message`/`commit_loan`/`discard_loan`).

**Repo:** `crates/zerodds-c-api/src/publisher_ffi.rs` (writer statuses,
`get_matched_subscriptions` from `reader_proxies`) + `extra_ffi.rs`
(instance ops, loan hooks) + `shm_loan_ffi.rs` (zero-copy backend). The loan
API has two transparently selected paths: heap box without activation; real
same-host zero-copy with the `flatdata-loan` feature + `zerodds_dw_enable_shm_loan`.
Both paths follow the byte-oriented FFI contract (spec non-goal "the C FFI is
byte-oriented"): the caller writes the **serialized CDR payload** into the loan
buffer — identical to `zerodds_dw_write`. `loan_message` returns a pointer into
a POSIX SHM slot for that, `commit_loan` finalizes the slot in place with no
staging copy (`commit_in_place`) and publishes it over RTPS
(`write_user_sample_borrowed` frames it with the encapsulation header → CDR
wire, interop-safe for cross-host/cross-vendor). A same-host reader reads the
same CDR body zero-copy from the segment. The loan state is keyed by
`(runtime, EntityId)`, so it is also usable via the runtime FFI
(`zerodds_writer_*`) the ROS-2 RMW bridge uses.

**Tests:** `extra_ffi::tests::capi_2_6_dw_register_unregister_lookup_instance`,
`capi_2_6_dw_get_key_value_reports_the_needed_length`, `capi_2_6_dw_loan_message_then_commit_or_discard`;
`shm_loan_e2e::capi_2_6_shm_loan_writer_to_reader_zero_copy`,
`capi_2_6_shm_loan_runtime_path_writer_to_reader_zero_copy`,
`capi_2_6_loan_without_shm_falls_back_to_heap`;
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_15_the_placeholders_in_set_qos_and_set_default_qos`.

**Status:** done — `zerodds_dw_set_qos` takes `DATAWRITER_QOS_DEFAULT` as it
takes NULL (the Publisher's default) and refuses `DATAWRITER_QOS_USE_TOPIC_QOS`
with `ZERODDS_BAD_PARAMETER`; the placeholder belongs to the creation alone.

### §2.7 DataReader

**Spec:** §2.7 — `read`/`take` (+`_w_condition`, `_next_sample`, `_instance`,
`_next_instance`), `return_loan`, `get_key_value`, `lookup_instance`,
`create`/`delete_readcondition`, `create_querycondition`, 6 status getters,
`wait_for_historical_data`, `get_matched_publications(_data)`,
`get_topicdescription`, `get_subscriber`, `get`/`set_qos`, `wait_for_matched`.

**Repo:** `crates/zerodds-c-api/src/subscriber_ffi.rs` (reader statuses,
`read` non-destructive via a local `read_cache`,
`read`/`take_instance`/`_next_instance` via `sample_array_filter_*`,
`_w_condition` via condition state mask) + `extra_ffi.rs`
(`get_matched_publications`). `wait_for_historical_data`: Volatile returns Ok
immediately, TransientLocal via `crates/dcps/src/durability_service.rs`.

**Tests:** `subscriber_ffi::tests::capi_2_7_take_on_empty_returns_no_data`,
`capi_2_7_return_loan_clears_array`, `capi_2_7_statuses_default_ok`,
`capi_2_7_cft_reader_without_type_or_schema_is_refused_for_a_field_filter`;
`extra_ffi::tests::capi_2_7_dr_get_matched_publications_empty`;
`crates/zerodds-c-api/tests/presentation.rs::the_samples_of_an_instance_are_consecutive`,
`topic_scope_with_ordered_access_keeps_the_write_order`,
`group_scope_with_ordered_access_takes_one_sample_at_a_time`;
`crates/zerodds-c-api/src/subscriber_ffi.rs::tests::keep_last_keeps_the_newest_of_the_instance`,
`a_best_effort_reader_over_its_instance_limit_evicts_the_oldest`,
`a_reliable_reader_over_its_instance_limit_holds_the_sample_back`;
`tests/reader_resource_limits.rs::a_reliable_c_reader_over_its_instance_limit_rejects_and_delivers_later`;
`crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs::dcps_2_2_2_4_1_15_the_placeholders_in_set_qos_and_set_default_qos`.

**Status:** done — HISTORY `KEEP_LAST` and RESOURCE_LIMITS
`max_samples`/`max_samples_per_instance` as in the typed reader (DDS 1.4
§2.2.3.18, §2.2.3.19); only `max_instances` was applied. `zerodds_dr_set_qos`
takes `DATAREADER_QOS_DEFAULT` as it takes NULL (the Subscriber's default) and
refuses `DATAREADER_QOS_USE_TOPIC_QOS` with `ZERODDS_BAD_PARAMETER`.

---

## §3 QoS structures

### §3.1 22 policy structs + composite sets (`#[repr(C)]`)

**Spec:** §3 — all 22 normative DDS QoS policies plus the 6 composite QoS sets
(DP/DPF/Topic/Publisher/Subscriber/DataWriter/DataReader) as `#[repr(C)]` with
exact field layout.

**Repo:** `crates/zerodds-c-api/src/qos_ffi.rs` defines all 22 policy structs +
the composite sets.

**Tests:** `qos_ffi::tests::capi_1_2_duration_roundtrip`, `capi_3_1_duration_infinite_roundtrip`,
`capi_1_2_dw_qos_default_from_null`.

**Status:** done

### §3.2 Conversion C → Rust

**Spec:** §3 — `*_qos_from_c` convert the caller buffer into DCPS QoS.

**Repo:** `qos_ffi::{dpf_qos_from_c, dp_qos_from_c, topic_qos_from_c,
pub_qos_from_c, sub_qos_from_c, dw_qos_from_c, dr_qos_from_c}`.

**Tests:** `qos_ffi::tests::capi_3_2_dp_qos_userdata_passthrough`,
`capi_3_2_partition_cstring_array_passthrough`.

**Status:** done

### §3.3 Conversion Rust → C

**Spec:** §3 — implicit in the `*_get_qos` path: Rust QoS snapshot into the
caller buffer.

**Repo:** `qos_ffi::{dp/topic/pub/sub/dw/dr_qos_to_c}` — all 6 with a
variable-length buffer path for UserData/TopicData/GroupData (caller buffer +
`OutOfResources` if too small).

**Tests:** `extra_ffi::tests::capi_3_3_dp_set_get_qos_userdata_roundtrip`.

**Status:** done

---

## §4 Status structures

### §4.1 13 status structures (`#[repr(C)]`)

**Spec:** §4 — all normative status structures (Inconsistent, SampleLost,
SampleRejected, LivelinessLost/Changed, Requested/Offered Deadline,
Requested/Offered IncompatibleQos, Subscription/Publication matched).

**Repo:** `topic_ffi.rs` (Inconsistent), `publisher_ffi.rs` (writer statuses),
`subscriber_ffi.rs` (reader statuses) — all `#[repr(C)]`.

**Tests:** `subscriber_ffi::tests::capi_2_7_statuses_default_ok`,
`topic_ffi::tests::capi_2_5_inconsistent_topic_status_default`.

**Status:** done

---

## §5 Sample API

### §5.1 SampleInfo + SampleArray

**Spec:** §5 — `SampleInfo` as `#[repr(C)]` with all 13 fields; `SampleArray`
with `buffers + lengths + infos + count + loan_token`.

**Repo:** `subscriber_ffi.rs::ZeroDdsSampleInfo` (13 fields) +
`ZeroDdsSampleArray`.

**Tests:** `subscriber_ffi::tests::capi_2_7_take_on_empty_returns_no_data`,
`capi_2_7_return_loan_clears_array`.

**Status:** done

### §5.2 Loan-token contract

**Spec:** §5 — `loan_token` refers to an internal allocation block, freed via
`dr_return_loan`.

**Repo:** `subscriber_ffi.rs` — internal `LoanMemory` struct
(`payloads + buffers + lengths + infos`), `zerodds_dr_return_loan` frees it.

**Tests:** `subscriber_ffi::tests::capi_2_7_return_loan_clears_array`.

**Status:** done

---

## §6 Conditions + WaitSet

### §6.1 GuardCondition + StatusCondition + WaitSet

**Spec:** §6 — Guard/Status conditions + WaitSet with
`attach`/`detach`/`wait`/`get_conditions`.

**Repo:** `crates/zerodds-c-api/src/condition_ffi.rs` (GuardCondition,
StatusCondition, ReadCondition, QueryCondition, WaitSet + `waitset_wait`).
A StatusCondition triggers on the StatusChangedFlags of its entity
(`status_changes_of`): a writer's and a reader's from the runtime
(`user_writer_status_changes`, `user_reader_status_changes`),
DATA_AVAILABLE and DATA_ON_READERS from unread samples, INCONSISTENT_TOPIC
from the topic's count; `entities::note_status_entity` tells what the
untyped entity pointer is. It triggered whenever a mask was set.

**Tests:** `condition_ffi::tests::capi_6_1_guardcondition_lifecycle_and_trigger`,
`capi_6_1_statuscondition_lifecycle_and_mask`, `capi_6_1_condition_header_at_offset_zero`,
`capi_6_1_a_status_condition_triggers_on_the_entitys_flags`.

**Status:** done

### §6.2 ReadCondition + QueryCondition

**Spec:** §6/§2.7 — `dr_create_readcondition` + `dr_create_querycondition` with
state mask and (Query) filter expression + parameters.

**Repo:** `condition_ffi.rs` (structs + create) + `subscriber_ffi.rs` (trigger
evaluates the state mask against the reader cache; QueryCondition additionally
the filter expression via `zerodds-sql-filter`).

**Tests:** `subscriber_ffi::tests::capi_2_7_cft_reader_without_type_or_schema_is_refused_for_a_field_filter`.

**Status:** done

---

## §7 Built-in topic data

### §7.1 4 BuiltinTopicData structures

**Spec:** §7 — Participant, Topic, Publication, Subscription as `#[repr(C)]`;
the discovery/matched getters fill them.

**Repo:** `builtin_ffi.rs` (4 structs + `get_discovered_*`);
`dw_get_matched_subscription_data` / `dr_get_matched_publication_data` via
`DcpsRuntime::user_writer_matched_subscription_data` /
`user_reader_matched_publication_data`: a discovered endpoint from the SEDP
cache, an endpoint of the same participant from its own latest
announcement; a handle with no match answers `ZERODDS_BAD_PARAMETER`.

**Tests:** `builtin_ffi::tests::capi_2_2_discovered_topics_empty_initially`,
`capi_7_1_discovered_publications_count_starts_zero`,
`capi_7_1_discovered_participant_data_unknown_handle_returns_error`;
`extra_ffi::tests::capi_7_1_matched_data_of_a_same_participant_pair`.

**Status:** done

---

## §8 Status codes

### §8.1 15 status codes

**Spec:** §8 — 15 status codes (`0`=OK, `-1`..`-14`).

**Repo:** `crates/zerodds-c-api/src/lib.rs::ZeroDdsStatus` enum with all 15 codes.

**Tests:** used across the whole suite, e.g.
`factory_ffi::tests::capi_2_1_delete_with_null_handles_returns_bad_handle`
(checks `BadHandle`).

**Status:** done

---

## §9 Memory-ownership contract

### §9.1 Paired allocation/free paths

**Spec:** §9 — ownership table: `*_create` pairs with `*_destroy`,
`dr_take` payloads with `return_loan`, `*_get_qos` strings static (no free),
`topic_get_name`/`version` static.

**Repo:** one dedicated free path per allocation function
(`zerodds_dpf_create_participant`/`_delete_participant`,
`zerodds_dr_take`/`_return_loan`, `zerodds_topic_get_name`/`zerodds_string_free`).

**Tests:** `factory_ffi::tests::capi_1_1_create_and_delete_participant_clean_lifecycle`,
`subscriber_ffi::tests::capi_2_7_return_loan_clears_array`.

**Status:** done

---

## §10 Stability

### §10.1 ABI stability from 1.0.0-rc.1

**Spec:** §10 — `include/zerodds.h` is ABI-stable from `1.0.0-rc.1`;
`#[repr(C)]` layouts; function/status-code additions are additive, layout
breaks only on a major bump.

**Repo:** `crates/zerodds-c-api/include/zerodds.h` (cbindgen-generated); symbol
snapshot `tests/abi.snapshot.json` (additive enforced, removal = audit fail).

**Tests:** `abi_compat::capi_10_1_abi_snapshot_matches`.

**Status:** done

---

## §11 Test obligation

### §11.1 Round-trip + header-compile tests

**Spec:** §11 — at least one round-trip test per function against a
two-participant setup; header-compile test.

**Repo:** unit tests in every `*_ffi` module; integration `smoke_ffi.rs`
(two-participant pub-sub round-trip); header compile in the C++/C# smoke
(`crates/cpp/`).

**Tests:** `smoke_ffi::capi_11_1_ffi_pub_sub_roundtrip`,
`abi_compat::capi_10_1_abi_snapshot_matches`, `cargo test -p zerodds-c-api`.

**Status:** done

---

## §12 Cross-reference to related vendor specs

### §12.1 Cross-reference list

**Spec:** §12 — references to `zerodds-listener-callbacks-1.1.md`,
`zerodds-async-1.0.md`, `zerodds-java-omgdds-1.0.md`.

**Repo:** `docs/specs/zerodds-c-api-1.0.md` §12 (documentation cross-reference,
no code requirement).

**Tests:** —

**Status:** n/a (informative) — a pure documentation cross-reference with no
implementable normative requirement.

---

## §13 FFI surface status

### §13.1 Full surface delivered

**Spec:** §13 — the exposed FFI surface (DPF/DP/Topic/Pub+DW/Sub+DR/QoS/
Conditions/Built-in/Listener/instance ops/loan/matched listings); the
authoritative item status lives in this coverage audit.

**Repo:** `crates/zerodds-c-api/` — all surface groups are exposed, incl. the
loan API (§2.6, real SHM zero-copy), matched pubs/subs listings (§2.6/§2.7),
listener wire-up (`zerodds_poll_listeners`, see `zerodds-listener-callbacks-1.1.md`)
and split `read`/`take` via the reader read cache (§2.7).

**Tests:** `abi_compat::capi_10_1_abi_snapshot_matches` (surface snapshot);
`smoke_ffi::capi_11_1_ffi_pub_sub_roundtrip`.

**Status:** done

### §13.2 Runtime FFI: delivery modes + zero-copy + event-driven raw readiness

**Spec:** a ZeroDDS extension beyond the OMG DCPS-PSM-C, normative in
`docs/specs/zerodds-delivery-modes-1.0.md`; consumed by the ROS-2 RMW bridge
(see the `ros2-rmw` coverage). The runtime path (`zerodds_writer_*`/
`zerodds_reader_*`) picks a per-endpoint delivery mode and offers real same-host
zero-copy on both sides plus a blocking raw-readiness source.

**Repo:** `crates/zerodds-c-api/src/lib.rs` + `shm_loan_ffi.rs`:

- `zerodds_writer_set_delivery_mode(w, mode)` — `0`=Portable (default,
  interop-safe, CDR on the wire), `1`=RawSameHost (zero-copy/zero-serialize,
  same-host, no RTPS), `2`=Iceoryx returns `Unsupported` (Iceoryx runs through the
  dedicated `zerodds_writer_enable_iceoryx`/`zerodds_reader_enable_iceoryx`,
  feature `delivery-iceoryx`).
- `zerodds_writer_enable_shm_loan` — enables the writer's POSIX-SHM loan path.
- `zerodds_reader_enable_shm` / `zerodds_reader_take_shm` / `zerodds_reader_release_shm`
  — reader-side zero-copy take: `take_shm` returns a pointer into the SHM slot
  (valid until `release_shm`), `NoData` when nothing is pending.
- `zerodds_reader_raw_wait(reader, timeout_ms)` — blocks event-driven on the
  reader's raw source (RawSameHost SHM change-generation futex or iceoryx2
  listener), `Ok` on a real wake, `NoData` on timeout; lock-free (clones the
  backend/subscriber handle before parking). The RMW bridge folds this into
  `rmw_wait` via a doorbell thread.

**Tests:** `shm_loan_e2e::capi_13_2_delivery_mode_setter_validation`,
`capi_13_2_raw_same_host_mode_writer_to_reader`, `capi_2_6_shm_loan_writer_to_reader_zero_copy`,
`capi_2_6_shm_loan_runtime_path_writer_to_reader_zero_copy`,
`capi_2_6_loan_without_shm_falls_back_to_heap`.

**Status:** done

---

## §14 Calls for the PSM C++ layer

### §14.1 QosProvider calls

**Spec:** the C layer of DDS-PSM-Cxx 1.0 §7.5 (QosProvider): read a document, answer the QoS of every entity kind with inheritance and profile names.

**Repo:** `crates/zerodds-c-api/src/qos_provider_ffi.rs`: `zerodds_qosprovider_create` (URIs `file:`, `data:`, `http:`, `https:` through rustls; other schemes `Unsupported`), `zerodds_qosprovider_participant_qos`/`publisher_qos`/`subscriber_qos`/`topic_qos`/`datawriter_qos`/`datareader_qos`, `zerodds_qosprovider_destroy`.

**Tests:** `qos_provider::capi_14_1_a_provider_answers_the_qos_of_every_entity_kind_with_inheritance`, `capi_14_1_a_data_uri_and_an_http_uri_name_the_document_too`, `capi_14_1_an_unknown_scheme_is_unsupported_and_a_missing_file_or_a_closed_https_port_is_bad_parameter`. Commits 4ed2678ac5b, 0e91cffd853, f6122bdda93.

**Status:** done

### §14.2 Type description from IDL and DDS-XML

**Spec:** DDS-PSM-Cxx 1.0 §7.10 (TypeProvider/DynamicType) and DDS-XTypes 1.3: describe the types of a document with members, keys, enumerators, aliases and arrays.

**Repo:** `crates/zerodds-c-api/src/types_ffi.rs`: `zerodds_types_load` (IDL and DDS-XML document, scoped names resolved) and `zerodds_types_describe_idl`.

**Tests:** `types_load::capi_14_2_idl_types_are_described_with_members_keys_enumerators_and_aliases`, `capi_14_2_a_dds_xml_type_library_is_described_like_the_idl_it_stands_for`, `capi_14_2_a_document_that_cannot_be_read_and_an_unknown_scheme_are_refused`. Commits 7d5ea3d45b3, 8985c6ba21b, f6122bdda93, 360803fd054.

**Status:** done

### §14.3 Dynamic types from IDL text

**Spec:** DDS-XTypes 1.3 §7.5 (DynamicType, DynamicData) through the C layer: type from IDL, identity as for a compiled type, encode and decode a value as JSON.

**Repo:** `crates/zerodds-c-api/src/dyntype_ffi.rs`: `zerodds_dyntype_from_idl`, `_name`, `_extensibility`, `_is_keyed`, `_type_object`, `_dependency_count`, `_dependency`, `_default_json`, `_encode_json`, `_decode_json`, `_bytes_free`, `_destroy`.

**Tests:** `dyntype::capi_14_3_a_type_from_idl_has_the_identity_of_a_compiled_one_and_a_value_round_trips`, `capi_14_3_idl_that_does_not_parse_or_a_name_it_does_not_declare_is_bad_parameter`. Commit 6909f5fe2aa.

**Status:** done

### §14.4 QueryCondition: setters and reads with a condition

**Spec:** DDS 1.4 §2.2.2.5.9 (QueryCondition) and §2.2.2.5.3.8 ff. (read/take with a condition): replace expression and parameters; `read`/`take` and the instance variants apply the expression.

**Repo:** `crates/zerodds-c-api/src/condition_ffi.rs`: `zerodds_querycondition_set_expression`, `zerodds_querycondition_set_parameters`; `zerodds_dr_read_w_condition`, `zerodds_dr_take_w_condition`, `zerodds_dr_read_instance_w_condition`, `zerodds_dr_take_instance_w_condition`, `zerodds_dr_read_next_instance_w_condition`, `zerodds_dr_take_next_instance_w_condition`.

**Tests:** `query_condition_update::capi_14_4_a_query_condition_takes_a_new_expression_and_new_parameters`, `query_condition_read::psmcxx_2_1_read_and_take_with_a_query_condition_return_only_the_samples_the_expression_selects`, `capi_14_4_a_query_condition_without_a_type_has_no_data_to_judge_when_empty_and_refuses_a_sample_it_cannot_read`. Commits 267fcd18f01, d7324a52745, 0ab5db250d6, f6122bdda93.

**Status:** done

### §14.5 Listener getters of publisher, subscriber and topic

**Spec:** DDS 1.4 §2.2.2.2.1.x (`get_listener` of the entities): return the table set last.

**Repo:** `crates/zerodds-c-api/src/listener_ffi.rs`: `zerodds_pub_get_listener`, `zerodds_sub_get_listener`, `zerodds_topic_get_listener` (beside `zerodds_dp_get_listener`).

**Tests:** `listener_ffi::tests::capi_14_5_pub_sub_topic_set_get_listener_roundtrip`, `capi_14_5_dp_set_get_listener_roundtrip`. Commits e90af94546e, 52884faab00.

**Status:** done

### §14.6 enable, status changes, instance handle

**Spec:** DDS 1.4 §2.2.2.1.1 (Entity): `enable`, `get_status_changes`, `get_instance_handle` and the factory's `autoenable_created_entities` for the C entities.

**Repo:** `crates/zerodds-c-api/src/`: `zerodds_{dp,pub,sub,topic,dw,dr}_enable`, `_get_status_changes`, `_get_instance_handle`.

**Tests:** `entity_enable::capi_14_6_entities_of_a_participant_that_does_not_autoenable_are_created_disabled`, `capi_14_6_a_writer_of_a_publisher_that_does_not_autoenable_is_not_announced_until_enabled`, `capi_14_6_instance_handles_are_the_ones_contains_entity_and_the_matched_lists_use`, `capi_14_6_status_changes_show_what_happened_and_clear_when_the_status_is_read`; `entity_enable_factory::capi_14_6_a_participant_of_a_factory_that_does_not_autoenable_is_created_disabled`. Commits 789ac482d54, e0195cfe3cd.

**Status:** done

### §14.7 Key hash of an instance

**Spec:** DDS 1.4 §2.2.2.4.2.x (`lookup_instance`, `register_instance`) and DDSI-RTPS §9.6.3.8 (KeyHash): the key hash of a registered instance.

**Repo:** `crates/zerodds-c-api/src/instance_ffi.rs`: `zerodds_dw_instance_key_hash` (unknown handle: `BadParameter`).

**Tests:** `instance_key_hash::capi_14_7_the_key_hash_of_a_registered_instance_comes_back_and_an_unknown_handle_is_refused`; `dw_write_derives_the_key::capi_14_7_a_write_registers_the_instance_of_the_key_its_body_carries`. Commit b2ef9044822.

**Status:** done

### §14.8 Readers of the built-in subscriber

**Spec:** DDS 1.4 §2.2.5 and §2.2.2.5.2.7 (`lookup_datareader`): the readers of the topics `DCPSParticipant`, `DCPSTopic`, `DCPSPublication`, `DCPSSubscription` with `read` and `take` of their samples and SampleInfo.

**Repo:** `crates/zerodds-c-api/src/builtin_reader_ffi.rs`: `zerodds_builtin_subscriber_lookup_datareader`, `zerodds_builtin_reader_kind`, `zerodds_builtin_reader_read`, `zerodds_builtin_samples_free`, `zerodds_builtin_sample_free`, `zerodds_builtin_reader_destroy`.

**Tests:** `builtin_reader::psmcxx_2_1_the_builtin_readers_hold_the_participant_topic_publication_and_subscription_discovery_found`.

**Status:** done

### §14.9 MultiTopic

**Spec:** DDS 1.4 §2.2.2.3.4 (MultiTopic) and Annex B.2 (expression): create, delete, replace the parameters, a reader on the MultiTopic with `read` and `take`.

**Repo:** `crates/zerodds-c-api/src/multitopic_ffi.rs`: `zerodds_topic_set_type_objects`, `zerodds_dp_create_multitopic`, `zerodds_dp_delete_multitopic`, `zerodds_multitopic_set_parameters`, `zerodds_sub_create_multitopic_reader`, `zerodds_multitopic_reader_read`, `zerodds_multitopic_reader_read_ex` (by instance, with state masks, `max_samples` and a query), `zerodds_multitopic_samples_free`, `zerodds_multitopic_reader_destroy`.

**Tests:** `crates/zerodds-c-api/tests/multitopic_c.rs::psmcxx_2_1_a_multitopic_joins_two_topics_and_is_not_deleted_while_a_reader_exists`.

**Status:** done — `zerodds_sub_create_multitopic_reader` takes the C
Subscriber's default for NULL and `DATAREADER_QOS_DEFAULT`; a MultiTopic has no
Topic QoS, `dcps.endpoint_qos_from_topic` does not apply there, and
`DATAREADER_QOS_USE_TOPIC_QOS` gives NULL (DDS 1.4 §2.2.2.5.2.5).

---

## Audit status

33 done / 0 partial / 0 open / 0 blocked / 1 n/a (informative).

Test run: in CI, crate tier and pillar jobs; the cited tests with the latest result of each job in the pipelines 8501 to 9053 of `main` (`python3 ci/coverage_results.py --document zerodds-c-api-1.0.md`):

* `cargo nextest run --profile merge -p zerodds-c-api --all-targets` (job `merge-rust-c-api`) — 80 tests green.

80 cited tests green, 0 not green.

Open items: none.
