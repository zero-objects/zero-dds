# `zerodds-py` v1.0 — Spec-Coverage

Audit der Vendor-Spec `docs/specs/zerodds-py-1.0.md` gegen den heutigen
Baum.

**Source:** `docs/specs/zerodds-py-1.0.md` (Vendor-Spec).

`crates/py/` ist eine PyO3-Brücke: die DCPS-Entitäten aus `crates/dcps/`
als Erweiterungsmodul `zerodds._core`, mit einem Python-Package darüber,
das `IdlTopic` über generiertem Code und den `ctypes`-Loader gegen
`libzerodds` mitbringt. Topic-Typen haben einen Codec: den Code, den
`zerodds-idlc generate --lang python` erzeugt (das Python-Backend von
`crates/lang-rules`), über der Wire-Laufzeit in
`runtime/python/zerodds_wire/`. Das Crate trägt ohne `--features
extension-module` nur die Platzhalter-Lib; das Modul baut maturin.

Daneben steht das XRCE-Endpoint-SDK in
`endpoints/python/zerodds_endpoint.py`, das diese Spec nicht beschreibt.

Implementation:

- `crates/py/` — PyO3-Brücke (`src/`) + Python-Package (`python/zerodds/`)
  + Test-Baum (`python/tests/`) + Beispiele + sphinx-Baum.

---

## §1 Architektur

### §1.1 Module-Layout

**Spec:** §1.1 — Crate-Layout mit `Cargo.toml` (crate-type `cdylib`+`rlib`),
`pyproject.toml` für maturin, `src/lib.rs`+`ffi.rs`,
`python/zerodds/{__init__,topic,aio,loader}.py`, `python/tests/` mit
`_generated/`, `examples/`, `docs/` sphinx und `runtime/python/`.

**Repo:** `crates/py/Cargo.toml` (`crate-type = ["cdylib", "rlib"]`,
Feature `extension-module`), `crates/py/pyproject.toml`
(`build-backend = "maturin"`, `python-source = "python"`,
`module-name = "zerodds._core"`), `crates/py/build.rs`
(`-undefined dynamic_lookup` auf Darwin), `crates/py/src/lib.rs`,
`crates/py/src/ffi.rs`, `crates/py/python/zerodds/__init__.py`,
`crates/py/python/zerodds/topic.py`, `crates/py/python/zerodds/aio.py`,
`crates/py/python/zerodds/loader.py`, `crates/py/python/tests/`
(Fixtures: `tests/_generated/*.idl` und ihr `zerodds-idlc`-Output),
`crates/py/examples/`, `crates/py/docs/conf.py`,
`runtime/python/zerodds_wire/`.

`maturin build` baut daraus ein abi3-Wheel mit `_core.abi3.so` und den
Python-Modulen.

**Tests:** `crates/py/python/tests/test_docs.py::py_1_1_examples_parse`,
`crates/py/python/tests/test_docs.py::py_1_1_literalincludes_point_at_existing_examples`,
`crates/py/python/tests/test_smoke.py::py_1_1_version_exposed`

**Status:** done

### §1.2 PyO3-Modul `zerodds._core` — PyClasses

Pro PyClass ein Item. Mapping aus DDS 1.4 §2.2.2.

#### §1.2.1 `DomainParticipantFactory` (PyClass)

**Spec:** §1.2 + §2.1 — PyClass `DomainParticipantFactory` mit
`instance()`, `create_participant(domain_id)`,
`create_participant_offline(domain_id)`,
`create_participant_fast(domain_id)`.

**Repo:** `crates/py/src/ffi.rs` (`PyFactory`) — `instance` als
`#[staticmethod]`, die drei Konstruktoren über
`zerodds_dcps::DomainParticipantFactory`; `create_participant_fast`
setzt `RuntimeConfig { tick_period: 20 ms, spdp_period: 100 ms }`.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_1_factory_singleton_and_offline_participant`,
`crates/py/python/tests/test_smoke.py::py_1_2_1_pub_sub_roundtrip_live`,
`crates/py/python/tests/test_loader_smoke.py::py_1_2_1_loader_factory_singleton`

**Status:** done

#### §1.2.2 `DomainParticipant` (PyClass)

**Spec:** §1.2 + §2.2 — PyClass `DomainParticipant` mit `domain_id`,
`topics_len`, `discovered_participants_count`,
`create_{bytes,shape}_topic`, `create_{publisher,subscriber}`,
`assert_liveliness`, `ignore_{participant,topic,publication,subscription}`,
`contains_entity`, `get_discovered_{topics,participants}`.

**Repo:** `crates/py/src/ffi.rs` (`PyParticipant`) — zusätzlich
`create_keyed_topic`, `create_bytes_contentfilteredtopic` und
`set_default_topic_qos` / `get_default_topic_qos`; die
`create_*_topic` nehmen ein optionales `qos` (`TopicQos` oder
`TOPIC_QOS_DEFAULT`). Die vier `ignore_*` und `contains_entity` nehmen den
`u64` einer `InstanceHandle`.

**Tests:** `crates/py/python/tests/test_participant_ignore.py::py_1_2_2_ignore_participant_unknown_handle_is_silent`,
`crates/py/python/tests/test_participant_ignore.py::py_1_2_2_contains_entity_false_for_unknown_handle`,
`crates/py/python/tests/test_participant_ignore.py::py_1_2_2_get_discovered_participants_offline_is_empty`,
`crates/py/python/tests/test_participant_ignore.py::py_1_2_2_assert_liveliness_offline_does_not_raise`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_2_topic_takes_a_topic_qos_or_the_participants_default`

**Status:** done

#### §1.2.3 `BytesTopic` (PyClass)

**Spec:** §1.2 — PyClass `BytesTopic` mit `name`, `type_name`.

**Repo:** `crates/py/src/ffi.rs` (`PyBytesTopic`) über
`Topic<RawBytes>`; `type_name` liest
`<RawBytes as DdsType>::TYPE_NAME` und ist damit an die Rust-Seite
gebunden statt neu geschrieben.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_3_bytes_topic_and_reader_are_creatable_offline`

**Status:** done

#### §1.2.4 `ShapeTopic` (PyClass)

**Spec:** §1.2 + §2.7 — PyClass `ShapeTopic` mit `name`, `type_name`,
Type-Name = `"ShapeType"`.

**Repo:** `crates/py/src/ffi.rs` (`PyShapeTopic`) über
`Topic<ShapeType>`; `type_name` liest
`<ShapeType as DdsType>::TYPE_NAME` aus `crates/dcps/src/interop.rs`.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_4_shape_topic_matches_vendor_interop_type_name`,
`crates/py/python/tests/test_shapesdemo_interop.py::py_1_2_4_shape_type_name_matches_shapesdemo_convention`

**Status:** done

#### §1.2.5 `Publisher` (PyClass)

**Spec:** §1.2 + §2.3 — PyClass `Publisher` mit
`create_bytes_writer(topic)`, `create_shape_writer(topic)`.

**Repo:** `crates/py/src/ffi.rs` (`PyPublisher`) — dazu die
`*_with_qos`-Varianten aus §6.2, `create_keyed_writer`,
`create_descriptor_writer` und `set_default_datawriter_qos` /
`get_default_datawriter_qos`; jedes `create_*_writer` nimmt ein optionales
`qos` (§2.3).

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_1_pub_sub_roundtrip_live`,
`crates/py/python/tests/test_qos.py::py_1_2_5_create_bytes_writer_with_qos_offline`,
`crates/py/python/tests/test_qos.py::py_1_2_5_create_shape_writer_with_qos_offline`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_set_default_datawriter_qos_resets_with_the_placeholder`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_get_default_datawriter_qos_is_a_copy`

**Status:** done

#### §1.2.6 `Subscriber` (PyClass)

**Spec:** §1.2 + §2.3 — PyClass `Subscriber` mit
`create_bytes_reader(topic)`, `create_shape_reader(topic)`.

**Repo:** `crates/py/src/ffi.rs` (`PySubscriber`) — dazu die
`*_with_qos`-Varianten, `create_keyed_reader`, `create_descriptor_reader`,
`create_bytes_reader_cft` für den Content-Filter aus §2.2.2.5.4 und
`set_default_datareader_qos` / `get_default_datareader_qos`; jedes
`create_*_reader` nimmt ein optionales `qos` (§2.3).

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_3_bytes_topic_and_reader_are_creatable_offline`,
`crates/py/python/tests/test_qos.py::py_1_2_6_create_bytes_reader_with_qos_offline`,
`crates/py/python/tests/test_qos_lifecycle_surface.py::py_1_2_6_content_filtered_topic_filters_samples`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_reader_without_qos_takes_the_subscribers_default`

**Status:** done

#### §1.2.7 `BytesWriter` (PyClass)

**Spec:** §1.2 + §2.4 — PyClass `BytesWriter` mit `write`,
`wait_for_matched_subscription`, `matched_subscription_count`,
`publication_matched_status`, `liveliness_lost_status`,
`offered_deadline_missed_status`.

**Repo:** `crates/py/src/ffi.rs` (`PyBytesWriter`) — dazu
`register_instance`, `lookup_instance`, `dispose`,
`unregister_instance` und `set_listener`/`clear_listener`. `write` und
die drei Wartefunktionen geben den GIL über `py.detach` frei.

**Tests:** `crates/py/python/tests/test_status_getters.py::py_1_2_7_publication_matched_status_shape`,
`crates/py/python/tests/test_status_getters.py::py_1_2_7_liveliness_lost_status_shape`,
`crates/py/python/tests/test_status_getters.py::py_1_2_7_offered_deadline_missed_status_shape`,
`crates/py/python/tests/test_qos_lifecycle_surface.py::py_1_2_7_bytes_writer_lifecycle_methods_present`

**Status:** done

#### §1.2.8 `BytesReader` (PyClass)

**Spec:** §1.2 + §2.5 — PyClass `BytesReader` mit `take`,
`wait_for_data`, `wait_for_matched_publication`,
`matched_publication_count`, `subscription_matched_status`,
`sample_lost_status`, `requested_deadline_missed_status`.

**Repo:** `crates/py/src/ffi.rs` (`PyBytesReader`) — dazu
`take_with_info` / `read_with_info`, die `(bytes, SampleInfo)`-Paare
liefern, `liveliness_changed_status` und
`set_listener`/`clear_listener`.

**Tests:** `crates/py/python/tests/test_status_getters.py::py_1_2_8_subscription_matched_status_shape`,
`crates/py/python/tests/test_status_getters.py::py_1_2_8_sample_lost_status_shape`,
`crates/py/python/tests/test_status_getters.py::py_1_2_8_requested_deadline_missed_status_shape`,
`crates/py/python/tests/test_qos_lifecycle_surface.py::py_1_2_8_bytes_take_with_info_returns_sample_info`

**Status:** done

#### §1.2.9 `Shape` (PyClass / Dataclass)

**Spec:** §1.2 + §2.7 — PyClass `Shape` mit Feldern `color`, `x`, `y`,
`shapesize` (default 30), `__repr__`, Konvertierungen `From<&PyShape>`
und `From<ShapeType>` in beide Richtungen.

**Repo:** `crates/py/src/ffi.rs` (`PyShape`) mit
`#[pyo3(signature = (color, x, y, shapesize=30))]` und den beiden
`From`-Implementierungen gegen `zerodds_dcps::interop::ShapeType`.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_9_shape_constructor_and_repr`,
`crates/py/python/tests/test_smoke.py::py_1_2_9_shape_default_shapesize_is_30`

**Status:** done

#### §1.2.10 `ShapeWriter` (PyClass)

**Spec:** §1.2 + §2.4 — PyClass `ShapeWriter` mit `write(shape)`,
`register_instance(shape)`, `dispose(shape)`,
`unregister_instance(shape)`, `wait_for_matched_subscription`.

**Repo:** `crates/py/src/ffi.rs` (`PyShapeWriter`) — `dispose` und
`unregister_instance` registrieren die Instanz nach, wenn
`lookup_instance` nil liefert, damit immer ein gültiges Handle
vorliegt (Spec §2.2.2.4.2.4).

**Tests:** `crates/py/python/tests/test_writer_lifecycle.py::py_1_2_10_register_instance_returns_nonzero_handle`,
`crates/py/python/tests/test_writer_lifecycle.py::py_1_2_10_register_instance_is_idempotent_for_same_key`,
`crates/py/python/tests/test_writer_lifecycle.py::py_1_2_10_lifecycle_full_sequence`

**Status:** done

#### §1.2.11 `ShapeReader` (PyClass)

**Spec:** §1.2 + §2.5 — PyClass `ShapeReader` mit `take`,
`wait_for_data`, `wait_for_matched_publication`.

**Repo:** `crates/py/src/ffi.rs` (`PyShapeReader`) — dazu
`take_with_info` / `read_with_info` und
`liveliness_changed_status`.

**Tests:** `crates/py/python/tests/test_status_getters.py::py_1_2_11_matched_publication_count_zero_offline`,
`crates/py/python/tests/test_listener.py::py_1_2_11_set_listener_on_shape_reader_offline`

**Status:** done

#### §1.2.12 `GuardCondition` (PyClass)

**Spec:** §1.2 + §2.6 — PyClass `GuardCondition` mit Konstruktor,
`set_trigger_value(bool)`, `get_trigger_value() -> bool`.

**Repo:** `crates/py/src/ffi.rs` (`PyGuardCondition`) über
`zerodds_dcps::condition::GuardCondition`.

**Tests:** `crates/py/python/tests/test_conditions.py::py_1_2_12_guard_condition_default_trigger_is_false`,
`crates/py/python/tests/test_conditions.py::py_1_2_12_guard_condition_set_trigger_roundtrip`,
`crates/py/python/tests/test_conditions.py::py_1_2_12_guard_condition_via_outer_namespace`

**Status:** done

#### §1.2.13 `WaitSet` (PyClass)

**Spec:** §1.2 + §2.6 — PyClass `WaitSet` mit Konstruktor,
`attach_guard_condition(gc)`, `wait(timeout_secs) -> int`.

**Repo:** `crates/py/src/ffi.rs` (`PyWaitSet`) über
`zerodds_dcps::condition::WaitSet`; `wait` gibt den GIL frei und wirft
`TimeoutError`, wenn nichts triggert. `attach_read_condition` und
`attach_query_condition` kommen aus §6.6 dazu.

**Tests:** `crates/py/python/tests/test_conditions.py::py_1_2_13_waitset_attach_and_wait_raises_timeout`,
`crates/py/python/tests/test_conditions.py::py_1_2_13_waitset_wakes_when_guard_condition_fires`,
`crates/py/python/tests/test_conditions.py::py_1_2_13_waitset_via_outer_namespace`

**Status:** done

### §1.3 Python-Wrapper `python/zerodds/`

#### §1.3.1 `__init__.py` — Re-Export

**Spec:** §1.3 — `zerodds.__init__` re-exportiert die `_core`-PyClasses
und `IdlTopic`/`IdlWriter`/`IdlReader` aus `topic.py`.

**Repo:** `crates/py/python/zerodds/__init__.py` — re-exportiert die
PyClasses samt `__version__`, die fünf QoS-Platzhalter `TOPIC_QOS_DEFAULT`,
`DATAWRITER_QOS_DEFAULT`, `DATAWRITER_QOS_USE_TOPIC_QOS`,
`DATAREADER_QOS_DEFAULT`, `DATAREADER_QOS_USE_TOPIC_QOS`, die Module
`sample_state`, `view_state`, `instance_state` und
`IdlTopic`/`IdlWriter`/`IdlReader` aus `topic.py`.
Fehlt
das Erweiterungsmodul, setzt `_CORE_AVAILABLE = False` und die
PyClasses werden zu Platzhaltern, die beim Instanziieren einen
`ImportError` mit der maturin-Zeile werfen — die pure-Python-Module
bleiben ohne Rust-Build benutzbar.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_1_version_exposed`,
`crates/py/python/tests/test_conditions.py::py_1_2_12_guard_condition_via_outer_namespace`,
`crates/py/python/tests/test_docs.py::py_1_3_1_api_rst_documents_every_extension_class`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_placeholders_are_module_constants`

**Status:** done

#### §1.3.2 `topic.py` — `IdlTopic` über einem generierten `TopicDescriptor`

**Spec:** §1.3 + §6.1 — `IdlTopic(participant, name, descriptor)` nimmt
nur einen `zerodds_wire.topic_descriptor.TopicDescriptor` an und legt das
Topic mit CompleteTypeObject, Schlüssel und Extensibility des Typs an;
`IdlWriter`/`IdlReader` kodieren und dekodieren mit dem generierten Code.

**Repo:** `crates/py/python/zerodds/topic.py` (`IdlTopic`, `IdlWriter`,
`IdlReader`) über `DomainParticipant.create_descriptor_topic` und die
PyClasses `DescriptorTopic`/`DescriptorWriter`/`DescriptorReader` in
`crates/py/src/ffi.rs`.

**Tests:** `crates/py/python/tests/test_idl_topic.py::py_1_3_2_idl_topic_rejects_a_non_topic_descriptor`,
`::py_1_3_2_idl_topic_exposes_type_name_from_the_descriptor`,
`::py_1_3_2_idl_writer_encodes_and_reader_decodes_roundtrip`,
`::py_1_3_2_idl_writer_rejects_wrong_type`,
`::py_1_3_2_idl_writer_passthrough_status`

**Status:** done

#### §1.3.3 `runtime/python` — `zerodds_wire`

**Spec:** §1 + §3 — die Wire-Laufzeit, auf die der generierte Code
aufsetzt.

**Repo:** `runtime/python/zerodds_wire/` (`Writer`, `Reader`,
`TopicDescriptor`, `OutOfRange`, Encapsulation und Byte-Ordnung) —
Alignment auf `min(N, MAXALIGN)` mit MAXALIGN vier unter XCDR2 und acht
unter XCDR1, DHEADER- und EMHEADER-Framing, PL_CDR1-Parameter.

**Tests:** `runtime/python/tests/test_wire.py`,
`crates/py/python/tests/test_idl.py::py_1_3_3_wire_string_alignment_padding`,
`::py_1_3_3_wire_reader_rejects_truncated_string`,
`::py_1_3_3_xcdr2_max_align_caps_double_at_four`

**Status:** done

#### §1.3.4 `loader.py` — pure-`ctypes`-Loader

**Spec:** §1.3 + §1.4 — Pure-`ctypes`-Loader gegen
`libzerodds.{so,dylib,dll}` aus `crates/zerodds-c-api/`. Folgt
`zerodds-ffi-loader-1.0` §3.1. Signaturen aus
`crates/zerodds-c-api/include/zerodds.h`.

**Repo:** `crates/py/python/zerodds/loader.py` (`load_library`,
`Runtime`, `Writer`, `Reader`, `DomainParticipantFactory`,
`ZeroDdsError`) — Auflösung über `ZERODDS_LIB`, das
Wheel-interne `_lib/`, `target/{debug,release}` im Entwicklungsbaum
und zuletzt den System-Linker.

**Tests:** `crates/py/python/tests/test_loader_smoke.py::py_1_3_4_loader_resolves_library`,
`crates/py/python/tests/test_loader_smoke.py::py_1_3_4_loader_runtime_create_participant_offline`,
`crates/py/python/tests/test_loader_smoke.py::py_1_3_4_loader_zerodds_error_is_runtime_error_subclass`

Die vier Tests überspringen, wenn keine `libzerodds` gefunden wird
(`cargo build -p zerodds-c-api` oder `ZERODDS_LIB`).

**Status:** done

### §1.4 Zwei-Pfad-Wahl

**Spec:** §1.4 — Zwei unabhängige Pfade: PyO3 (Performance,
RTPS-native) und pure-`ctypes` (Distro-Package, Zero-Build).

**Repo:** `crates/py/src/ffi.rs` für den PyO3-Pfad,
`crates/py/python/zerodds/loader.py` für den `ctypes`-Pfad. Die beiden
teilen nur Wire-Format und Domain-ID: `loader.py` importiert
`_core` nicht und läuft ohne Rust-Toolchain, `crates/py/src/ffi.rs` kennt
`libzerodds` nicht.

**Tests:** `crates/py/python/tests/test_loader_smoke.py::py_1_2_1_loader_factory_singleton`,
`crates/py/python/tests/test_smoke.py::py_1_2_1_factory_singleton_and_offline_participant`

**Status:** done

### Nicht-Ziel — RTPS direkt in reinem Python

**Spec:** Nicht-Ziele — „Direct RTPS wire in pure Python: the pure Python path goes via the ctypes loader bridge to the Rust library. There is no pure-Python RTPS datagram in v1.0 or v2.0.“

**Repo:** —

**Tests:** —

**Status:** open — der `ctypes`-Pfad braucht `libzerodds`; `runtime/python/zerodds_wire` kodiert CDR, sendet aber kein RTPS.

### §1.5 Schichten-Position

**Spec:** §1.5 — Layer 6 (PSMs / Bindings). Direkte Abhängigkeiten:
`zerodds-dcps` (Layer 4), `zerodds-c-api` (Layer 6 C-FFI).

**Repo:** `crates/py/Cargo.toml` — die Rust-Abhängigkeiten sind
`zerodds-dcps`, `zerodds-qos` und `zerodds-wire`; auf
`crates/zerodds-c-api/` greift der `ctypes`-Pfad zur Laufzeit über den
Loader zu, ohne Manifest-Kante. `crates/py/src/lib.rs` nennt die
Schicht im Crate-Doc.

**Tests:** `crates/py/src/lib.rs::dcps_re_export_compiles`

**Status:** done

## §2 OMG-API-Coverage (DDS 1.4 §2.2.2)

### §2.1 DomainParticipantFactory (DDS 1.4 §2.2.2.2.1)

**Spec:** §2.1 — Mapping-Tabelle: `get_instance()`,
`create_participant`, `create_participant_offline`, implizites
`delete_participant` via Python-GC.

**Repo:** `crates/py/src/ffi.rs` (`PyFactory`) —
`DomainParticipantFactory.instance()` als classmethod-artige
`#[staticmethod]`, `create_participant` und
`create_participant_offline` je auf die gleichnamige Rust-Operation.
Das Löschen hängt am Python-GC: `PyParticipant` hält den
`DomainParticipant`, dessen `Drop` die Rust-Seite abbaut.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_1_factory_singleton_and_offline_participant`,
`crates/py/python/tests/test_multiproc.py::py_2_1_multiproc_python_python_roundtrip`

**Status:** done

### §2.2 DomainParticipant (DDS 1.4 §2.2.2.2.2)

**Spec:** §2.2 — 12 Operations: `get_domain_id`, `create_topic`,
`create_publisher`, `create_subscriber`, `assert_liveliness`,
`ignore_{participant,topic,publication,subscription}`,
`contains_entity`, `get_discovered_{topics,participants}`.

**Repo:** `crates/py/src/ffi.rs` (`PyParticipant`) — alle zwölf.
`get_domain_id` ist das Property `domain_id`, `create_topic` sind die
drei getypten Konstruktoren `create_bytes_topic`,
`create_shape_topic` und `create_keyed_topic`. Ihr `qos` ist ein
`TopicQos` oder `TOPIC_QOS_DEFAULT` (auch `None`: der Default, den der
Participant hält, DDS 1.4 §2.2.2.2.1.5); dazu `set_default_topic_qos` /
`get_default_topic_qos` (§2.2.2.2.1.24/25). `create_publisher` und
`create_subscriber` nehmen `PUBLISHER_QOS_DEFAULT` /
`SUBSCRIBER_QOS_DEFAULT`.

**Tests:** `crates/py/python/tests/test_participant_ignore.py::py_2_2_ignore_topic_unknown_handle_is_silent`,
`crates/py/python/tests/test_participant_ignore.py::py_2_2_ignore_publication_unknown_handle_is_silent`,
`crates/py/python/tests/test_participant_ignore.py::py_2_2_ignore_subscription_unknown_handle_is_silent`,
`crates/py/python/tests/test_participant_ignore.py::py_2_2_get_discovered_topics_offline_is_empty`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_2_topic_takes_a_topic_qos_or_the_participants_default`

**Status:** done

### §2.3 Publisher / Subscriber (DDS 1.4 §2.2.2.4.1 / §2.2.2.5.1)

**Spec:** §2.3 — `Publisher.create_datawriter` →
`pub.create_{bytes,shape}_writer(topic)`,
`Subscriber.create_datareader` →
`sub.create_{bytes,shape}_reader(topic)`.

**Repo:** `crates/py/src/ffi.rs` (`PyPublisher`, `PySubscriber`) —
je Topic-Typ ein Konstruktor, jeweils mit `*_with_qos`-Variante;
`crates/py/src/qos.rs` (`writer_qos_arg`, `reader_qos_arg`,
`writer_default_arg`, `reader_default_arg`, `PyQosPlaceholder`). Das `qos`
jedes `create_*_writer` / `create_*_reader` (DDS 1.4 §2.2.2.4.1.5,
§2.2.2.5.2.5): weggelassen, `None` oder `*_QOS_DEFAULT` ist der Default, den
Publisher oder Subscriber beim Aufruf hält; `*_QOS_USE_TOPIC_QOS` dieser
Default mit der Topic-QoS darüber, bei einem `BytesContentFilteredTopic` der
des verbundenen Topic; ein `DataWriterQos` / `DataReaderQos` dieser Wert.
Mit `dcps.endpoint_qos_from_topic` nimmt der Default die Topic-QoS wie
`*_QOS_USE_TOPIC_QOS`. Aufgelöst wird über
`zerodds_dcps::EndpointQosArg::resolve`, die Regel der Rust-API. Ein
Platzhalter der anderen Seite wirft `ValueError`, jedes andere Objekt
`TypeError`; `set_default_datawriter_qos` / `set_default_datareader_qos`
weisen `*_USE_TOPIC_QOS` mit `ValueError` ab, `*_QOS_DEFAULT` setzt den
Default zurück.

**Tests:** `crates/py/python/tests/test_qos.py::py_2_3_create_shape_reader_with_qos_offline`,
`crates/py/python/tests/test_smoke.py::py_1_2_1_pub_sub_roundtrip_live`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_placeholder_has_no_constructor`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_topic_deadline_reaches_an_endpoint_with_use_topic_qos`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_writer_without_qos_takes_the_publishers_default`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_writer_with_a_qos_value_takes_it_as_it_is`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_writer_use_topic_qos_copies_the_topic_qos`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_writer_qos_refuses_a_reader_placeholder_and_other_objects`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_set_default_datawriter_qos_resets_with_the_placeholder`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_reader_without_qos_takes_the_subscribers_default`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_reader_use_topic_qos_copies_the_topic_qos`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_reader_of_a_content_filtered_topic_takes_the_related_topic`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_endpoint_qos_from_topic_makes_the_default_take_the_topic_qos`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_without_endpoint_qos_from_topic_the_default_stays`,
`crates/py/tests/contract_dcps.rs::dcps_2_2_2_4_1_5_a_descriptor_endpoint_resolves_its_qos_as_create_datawriter_does`

**Status:** done

### §2.4 DataWriter (DDS 1.4 §2.2.2.4.2)

**Spec:** §2.4 — Mapping-Tabelle: `write`, `register_instance`,
`unregister_instance`, `dispose`, `get_matched_subscriptions`,
`get_publication_matched_status`, `get_liveliness_lost_status`,
`get_offered_deadline_missed_status` plus
`wait_for_matched_subscription` sync-helper.

**Repo:** `crates/py/src/ffi.rs` (`PyBytesWriter`, `PyShapeWriter`,
`PyKeyedWriter`) — `get_matched_subscriptions` ist
`matched_subscription_count`, die drei Status-Getter liefern die
Tupel der Spec-Struktur. `get_qos()` liefert ein `DataWriterQos` (auch
`DescriptorWriter` und `IdlWriter`).

**Tests:** `crates/py/python/tests/test_writer_lifecycle.py::py_2_4_dispose_does_not_raise`,
`crates/py/python/tests/test_writer_lifecycle.py::py_2_4_unregister_instance_does_not_raise`,
`crates/py/python/tests/test_status_getters.py::py_2_4_matched_subscription_count_zero_offline`,
`crates/py/python/tests/test_qos_lifecycle_surface.py::py_2_4_keyed_register_instance_returns_real_handle`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_writer_with_a_qos_value_takes_it_as_it_is`

**Status:** done

### §2.5 DataReader (DDS 1.4 §2.2.2.5.3)

**Spec:** §2.5 — `take`, `wait_for_data`, `wait_for_matched_publication`,
`matched_publication_count`, `subscription_matched_status`,
`sample_lost_status`, `requested_deadline_missed_status`. `read`
und `wait_for_historical_data` bewusst weggelassen.

**Repo:** `crates/py/src/ffi.rs` (`PyBytesReader`, `PyShapeReader`,
`PyKeyedReader`). Über die Spec-Liste hinaus liegen
`read_with_info` und `take_with_info` an, die je Sample die
`SampleInfo` mitliefern — `read` ohne `SampleInfo` bleibt weg, wie die
Spec es sagt. `get_qos()` liefert ein `DataReaderQos` (auch
`DescriptorReader` und `IdlReader`).

**Tests:** `crates/py/python/tests/test_qos_lifecycle_surface.py::py_1_2_8_bytes_take_with_info_returns_sample_info`,
`crates/py/python/tests/test_status_getters.py::py_1_2_8_subscription_matched_status_shape`,
`crates/py/python/tests/test_smoke.py::py_1_2_1_pub_sub_roundtrip_live`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_reader_use_topic_qos_copies_the_topic_qos`

**Status:** done

### §2.6 WaitSet / Conditions (DDS 1.4 §2.2.2.6)

**Spec:** §2.6 — `WaitSet`, `GuardCondition` mit
`attach_guard_condition`, `wait`, `set/get_trigger_value`.
`ReadCondition`/`QueryCondition` sind über §6.6 verfügbar.

**Repo:** `crates/py/src/ffi.rs` (`PyGuardCondition`, `PyWaitSet`),
`crates/py/src/conditions.rs` für die beiden Reader-Conditions.

Die Spec sagt in §2.6, das äussere `zerodds`-Namespace re-exportiere
`WaitSet` und `GuardCondition` noch nicht, und listet beide in §1.3 im
Re-Export-Block. `crates/py/python/zerodds/__init__.py` folgt §1.3:
beide sind über `zerodds.` und über `zerodds._core.` erreichbar, was
den §2.6-Zugang einschliesst.

**Tests:** `crates/py/python/tests/test_conditions.py::py_1_2_13_waitset_wakes_when_guard_condition_fires`,
`crates/py/python/tests/test_conditions.py::py_1_2_13_waitset_via_outer_namespace`,
`crates/py/python/tests/test_read_conditions.py::py_2_6_read_condition_attaches_to_waitset`

**Status:** done

### §2.7 ShapeType — Cross-Vendor-Interop-Type

**Spec:** §2.7 — `Shape`-PyClass byte-identisch zu `ShapeType` in
`crates/dcps/src/interop.rs`. Felder `color: String, x: i32, y: i32,
shapesize: i32` (default 30). Type-Name auf dem Wire = `"ShapeType"`.

**Repo:** `crates/py/src/ffi.rs` (`PyShape`, `shape_reference_octets`)
— die Konvertierung geht über `zerodds_dcps::interop::ShapeType`
selbst, es gibt keinen zweiten Codec auf der Rust-Seite.
`shape_reference_octets` gibt die Oktette dieses Codecs nach Python
zurück, damit der generierte Python-Code gegen ihn gemessen werden kann.

**Tests:** `crates/py/python/tests/test_idl.py::py_5_5_the_shapetype_codec_matches_the_rust_codec_octet_for_octet`,
`crates/py/python/tests/test_smoke.py::py_1_2_4_shape_topic_matches_vendor_interop_type_name`,
`crates/py/python/tests/test_shapesdemo_interop.py::py_1_2_4_shape_type_name_matches_shapesdemo_convention`

**Status:** done

## §3 IDL-Mapping — generierter Code über `zerodds_wire`

### §3.1 Mapping

**Spec:** §3.1 — `zerodds-idlc generate --lang python` erzeugt je Typ
eine Dataclass, ihre Kodierfunktionen und `ZD_TOPIC_DESCRIPTORS`; die
Mapping-Tabelle (Ganzzahlen, Gleitkomma, Strings, `sequence`, `T[N]`,
`map`, `@optional`, `enum`, `union`, `struct`); ein beschränkter Wert
über seiner Schranke wird mit `OutOfRange` abgewiesen, bevor ein Byte
geschrieben ist; der Decoder wendet `@try_construct` an (XTypes 1.3
§7.2.2.4.4.4.9).

**Repo:** `crates/lang-rules/src/adapter/python.rs` (das Python-Mapping),
`crates/lang-rules/src/emit/encode.rs` (der gemeinsame Codec-Walk samt
Schrankenprüfung), `tools/idlc` (`generate --lang python`),
`runtime/python/zerodds_wire/`.

**Tests:** `crates/py/python/tests/test_idl.py::py_3_1_fixed_array_roundtrip`,
`::py_3_1_enum_unknown_value_raises`, `::py_3_1_generated_bounds_roundtrip_and_enforced`,
`::py_3_1_a_union_without_default_writes_only_the_discriminator`,
`::py_3_1_xcdr2_optional_present_flag_then_align`,
`::py_3_1_xcdr2_sequence_of_struct_has_dheader_primitive_array_does_not`

**Status:** partial — die Elementzahl eines festen Arrays prüft der
Encoder nicht: zu viele Elemente werden gekürzt, zu wenige werfen
`IndexError` (`test_fixed_array_count_is_refused_on_encode`,
`xfail(strict=True)`).

### §3.2 Beispiel

**Spec:** §3.2 — IDL, generiertes Modul, `IdlTopic` über seinem
Deskriptor.

**Repo:** `crates/py/examples/03_idl_topic.idl`,
`crates/py/examples/03_idl_topic_gen.py` (der `zerodds-idlc`-Output),
`crates/py/examples/03_idl_topic.py`.

**Tests:** `crates/py/python/tests/test_docs.py::py_1_1_examples_parse`,
`crates/py/python/tests/test_idl.py::py_5_5_the_shapetype_codec_matches_the_rust_codec_octet_for_octet`

**Status:** done

## §4 Test-Pflicht

### §4.1 Test-Inventar

**Spec:** §4 — pytest über `crates/py/python/tests/`, Fixtures in
`tests/_generated/` als IDL plus ihr unveränderter `zerodds-idlc`-Output,
die eigenen Tests der Laufzeit in `runtime/python/tests/`.

**Repo:** achtzehn Dateien in `crates/py/python/tests/` — darunter
`test_smoke.py` (sieben Tests), `test_idl.py` (vierundvierzig
Testfunktionen über den generierten Fixtures), `test_idl_topic.py`,
`test_qos.py`, `test_qos_lifecycle_surface.py`,
`crates/py/python/tests/test_qos_placeholders.py`, `test_status_getters.py`, `test_writer_lifecycle.py`,
`test_participant_ignore.py`,
`test_conditions.py`, `test_read_conditions.py`, `test_listener.py`,
`test_aio.py`, `test_loader_smoke.py`,
`test_loader_declares_extensibility.py`, `test_multiproc.py`,
`test_shapesdemo_interop.py`, `test_docs.py` — dazu der ROS-2-Baum aus
§6.4 und `runtime/python/tests/test_wire.py`.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_1_version_exposed`,
`::py_1_2_1_factory_singleton_and_offline_participant`,
`::py_1_2_3_bytes_topic_and_reader_are_creatable_offline`,
`::py_1_2_4_shape_topic_matches_vendor_interop_type_name`,
`::py_1_2_9_shape_constructor_and_repr`, `::py_1_2_9_shape_default_shapesize_is_30`,
`::py_1_2_1_pub_sub_roundtrip_live`; die Testfunktionen von `test_idl.py`.

**Status:** done

### §4.2 Rust-seitiges Test-Inventar

**Spec:** §4 — kein Rust-Test-Inventar, weil das Crate ohne
`--features extension-module` eine Platzhalter-Lib ohne API ist; die
Spec-Compliance wird pytest-seitig verifiziert.

**Repo:** `crates/py/src/lib.rs` — die vier Module `ffi`, `qos`,
`listener` und `conditions` hängen an `#[cfg(feature =
"extension-module")]`. In `src/` steht ein Rust-Test,
`dcps_re_export_compiles`, der prüft, dass `zerodds-dcps` als Abhängigkeit
erreichbar ist. `crates/py/tests/contract_dcps.rs` ist der Vertragstest
gegen `zerodds-dcps` (elf Tests): er prüft, was die Module `ffi`, `qos`,
`listener` und `conditions` von `zerodds-dcps` benutzen, ohne das
Erweiterungsmodul. Aussagen über das Verhalten der Python-API stehen auf
pytest-Fällen.

**Tests:** `crates/py/src/lib.rs::dcps_re_export_compiles`,
`crates/py/tests/contract_dcps.rs::dcps_2_2_2_4_1_5_a_descriptor_endpoint_resolves_its_qos_as_create_datawriter_does`

**Status:** done

## §5 Multi-Process / Cross-Vendor

### §5.1 Single-Process Python ↔ Python

**Spec:** §5 Tabelle Row 1 — Single-Process Python ↔ Python über
`zerodds._core` und `crates/dcps`.

**Repo:** `crates/py/src/ffi.rs` (`PyFactory::create_participant_fast`)
— zwei Participants derselben Domain in einem Prozess; das Matching
läuft über den In-Prozess-Discovery-Fastpath aus `crates/dcps`.

**Tests:** `crates/py/python/tests/test_smoke.py::py_1_2_1_pub_sub_roundtrip_live`,
`crates/py/python/tests/test_qos_lifecycle_surface.py::py_1_2_8_bytes_take_with_info_returns_sample_info`,
`crates/py/python/tests/test_qos_lifecycle_surface.py::py_1_2_6_content_filtered_topic_filters_samples`

**Status:** done

### §5.2 Multi-Process Python ↔ Python

**Spec:** §5 Tabelle Row 2 — Multi-Process lokal über RTPS/UDP +
SPDP/SEDP.

**Repo:** `crates/py/python/tests/test_multiproc.py` — zwei
`python -c`-Subprozesse, ein `BytesTopic`, eine Nutzlast; der
Subscriber beendet sich mit 0 und `OK`, sobald er sie hat.

**Tests:** `crates/py/python/tests/test_multiproc.py::py_2_1_multiproc_python_python_roundtrip`

**Status:** done

### §5.3 Cross-Vendor Python ↔ andere Sprachen

**Spec:** §5 Tabelle Row 3 — ShapeType-Wire byte-identisch zu
C++/Rust/Java/C#-Peers über gemeinsamen Topic-Type `"ShapeType"`.

**Repo:** `crates/py/python/tests/_generated/shape.idl` und das daraus
generierte Modul `shape_gen.py` +
`crates/py/src/ffi.rs::shape_reference_octets` (gibt zurück, was
`zerodds_dcps::interop::ShapeType::encode` schreibt) — die Referenz, gegen
die der generierte Python-Codec Oktett für Oktett gehalten wird.

**Tests:** `crates/py/python/tests/test_idl.py::py_5_5_the_shapetype_codec_matches_the_rust_codec_octet_for_octet`
(7 Parameter-Sätze, jeder Fall vergleicht die geschriebenen Oktetten mit
der Rust-Referenz aus demselben Prozess),
`crates/py/python/tests/test_idl.py::py_5_3_shapetype_byte_roundtrip`,
`crates/py/python/tests/test_shapesdemo_interop.py::py_1_2_4_shape_type_name_matches_shapesdemo_convention`
(Topic-Type-Name `"ShapeType"`). Kein Gate; alle drei laufen im
Default-Lauf von pytest.

**Status:** partial — die Byte-Identität Python ↔ Rust ist im Baum
gemessen. Für C++, Java und C# gibt es keine Messung im Repo: die
Interop-Matrix, die diese Spalten trägt, liegt auf dem Bench-Host und ist
nicht Teil dieses Baums. Rest als §5.3b geführt.

### §5.3b Byte-Identität Python ↔ C++/Java/C# im Baum

**Spec:** §5 Tabelle Row 3 — ShapeType-Wire byte-identisch zu
C++/Java/C#-Peers.

**Repo:** —

**Tests:** —

**Status:** open — es gibt keinen Testfall im Repo, der die vom
Python-Codec geschriebenen ShapeType-Oktetten gegen die der C++-, Java-
oder C#-Bindung hält. `shape_reference_octets` liefert diese Referenz
bisher nur für Rust. Plan: einen Golden-Vektor je Bindung wie in
`endpoints/python/test_byte_identity.py` (dort für `SensorReading`) auch
für `ShapeType` erzeugen und die vier Codecs gegen denselben Vektor
halten.

### §5.4 Cross-Vendor Python ↔ Cyclone-/Fast-DDS-ShapesDemo

**Spec:** §5 Tabelle Row 4 — gleiche XCDR2-LE-Konvention +
gleicher Type-Name + RTPS-2.5-Wire.

**Repo:** `matrix/zerodds-python/cyclone-*` und `matrix/zerodds-python/fastdds-*` — dieselbe Messung gegen Cyclone und Fast DDS

**Tests:** die Zellen dieser Optionssätze; dazu
`crates/py/python/tests/test_shapesdemo_interop.py::py_5_4_cross_vendor_participant_discovery_against_ddsperf`,
das die SPDP-Entdeckung gegen Cyclones `ddsperf` misst und
überspringt, wo `ddsperf` nicht im Pfad liegt

**Status:** done

### §5.5 Generierter Typ über `IdlTopic` ↔ Rust-Codegen

**Spec:** §5 Tabelle Row 5 — Oktetten gegen die Rust-Referenz gemessen.

**Repo:** `crates/py/src/ffi.rs` (`shape_reference_octets`) reicht die
Oktetten von `zerodds_dcps::interop::ShapeType::encode` an Python; das
Modul, das `zerodds-idlc` aus `tests/_generated/shape.idl` erzeugt,
schreibt sie auf der Python-Seite. Verglichen wird mit dem Codec, der im
selben Modul kompiliert ist, nicht mit einem aus einem Rust-Test
kopierten Literal. `wireprobe-python-matrix` misst die ganze
Python-Spalte gegen die Rust-Spalte.

**Tests:** `crates/py/python/tests/test_idl.py::py_5_5_the_shapetype_codec_matches_the_rust_codec_octet_for_octet`
(sieben Shapes, darunter eine leere und eine einbuchstabige Farbe sowie
`i32::MAX`/`i32::MIN`),
`crates/py/python/tests/test_idl.py::py_5_5_fixed_member_struct_byte_identical_to_rust_cpp`

**Status:** done

## §6 IDL-Topic, QoS, Async + erweiterte API

### §6.1 `IdlTopic` / `IdlWriter` / `IdlReader`

**Spec:** §6.1 — `IdlTopic(participant, name, descriptor)` über einem
generierten `TopicDescriptor`, liefert `IdlWriter[T]`/`IdlReader[T]`, die
mit dem generierten Code kodieren und dekodieren.

**Repo:** `crates/py/python/zerodds/topic.py` (`IdlTopic`, `IdlWriter`,
`IdlReader`) über `DescriptorTopic`/`DescriptorWriter`/`DescriptorReader`;
der Konstruktor weist alles ausser einem `TopicDescriptor` ab, und
`IdlTopic.type_name` kommt aus dem Deskriptor. `IdlTopic` nimmt ein
optionales `qos` (`TopicQos` oder `TOPIC_QOS_DEFAULT`), `create_writer` /
`create_reader` das `qos` aus §2.3. `create_descriptor_writer` /
`create_descriptor_reader` in `crates/py/src/ffi.rs` lösen es mit
`EndpointQosArg::resolve` auf und setzen DATA_REPRESENTATION darüber auf die
Repräsentation des Deskriptors: der generierte Codec führt genau diese
(XCDR1 oder XCDR2), weder ein Default noch die Topic-QoS ändert sie.

**Tests:** `crates/py/python/tests/test_idl_topic.py::py_1_3_2_idl_topic_rejects_a_non_topic_descriptor`,
`::py_1_3_2_idl_topic_exposes_type_name_from_the_descriptor`,
`::py_1_3_2_idl_writer_encodes_and_reader_decodes_roundtrip`,
`::py_1_3_2_idl_writer_rejects_wrong_type`, `::py_1_3_2_idl_writer_passthrough_status`,
`crates/py/python/tests/test_qos_placeholders.py::py_6_1_descriptor_endpoints_resolve_the_qos_and_keep_their_representation`,
`crates/py/tests/contract_dcps.rs::dcps_2_2_2_4_1_5_a_descriptor_endpoint_resolves_its_qos_as_create_datawriter_does`

**Status:** done

### §6.2 QoS-Builder (alle 22 Policies)

**Spec:** §6.2 — `DataWriterQos`/`DataReaderQos`-PyClass mit Settern
für alle 22 Policies aus DDS 1.4 §2.2.3 plus
`Publisher.create_*_writer_with_qos` /
`Subscriber.create_*_reader_with_qos`.

**Repo:** `crates/py/src/qos.rs` (`PyDataWriterQos`,
`PyDataReaderQos`) — Setter für Reliability, Durability,
DurabilityService, Deadline, LatencyBudget, Liveliness,
DestinationOrder, Lifespan, Ownership, OwnershipStrength, Partition,
Presentation, History, ResourceLimits, TransportPriority,
WriterDataLifecycle, TimeBasedFilter, ReaderDataLifecycle, UserData,
TopicData, GroupData, je auf der Seite, auf der DDS 1.4 §2.2.3 sie
führt. Ein unbekannter Kind-String wird als `ValueError` abgewiesen
statt still auf einen Default zu fallen. Die
`create_*_with_qos`-Konstruktoren liegen in `crates/py/src/ffi.rs` und
nehmen das `qos` aus §2.3 (einen QoS oder einen Platzhalter derselben
Seite). Dazu `PyTopicQos` (`TopicQos`, DDS 1.4 §2.2.2.3.2) mit Settern für
die Policies, die `copy_from_topic_qos` kopiert: DURABILITY,
DURABILITY_SERVICE, DEADLINE, LATENCY_BUDGET, LIVELINESS, RELIABILITY,
DESTINATION_ORDER, HISTORY, RESOURCE_LIMITS, TRANSPORT_PRIORITY, LIFESPAN,
OWNERSHIP, TOPIC_DATA und DATA_REPRESENTATION, und `PyQosPlaceholder`
(`QosPlaceholder`, ohne Konstruktor) mit den fünf Modulkonstanten aus DDS
1.4 §2.3.3. Eine Klasse `PublisherQos`, `SubscriberQos` oder
`DomainParticipantQos` hat die Bindung nicht.

**Tests:** `crates/py/python/tests/test_qos.py::py_6_2_writer_qos_defaults`,
`crates/py/python/tests/test_qos.py::py_6_2_writer_qos_setters_with_durations`,
`crates/py/python/tests/test_qos.py::py_6_2_reader_qos_full_setter_chain`,
`crates/py/python/tests/test_qos.py::py_6_2_writer_qos_rejects_unknown_reliability_kind`,
`crates/py/python/tests/test_qos.py::py_1_2_5_create_bytes_writer_with_qos_offline`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_2_topic_takes_a_topic_qos_or_the_participants_default`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_placeholders_are_module_constants`,
`crates/py/python/tests/test_qos_placeholders.py::py_2_3_placeholder_has_no_constructor`

**Status:** done

### §6.3 AsyncIO-API

**Spec:** §6.3 — `zerodds.aio` mit `AsyncBytesWriter`,
`AsyncBytesReader`, `AsyncShapeWriter`, `AsyncShapeReader`,
`AsyncWaitSet`; blockierende Aufrufe über eine
`asyncio.to_thread`-Brücke.

**Repo:** `crates/py/python/zerodds/aio.py` — die fünf Wrapper; jede
blockierende Operation läuft über `asyncio.to_thread`, die
nicht-blockierenden Getter gehen direkt durch.

**Tests:** `crates/py/python/tests/test_aio.py::py_6_3_async_wrappers_are_constructible`,
`crates/py/python/tests/test_aio.py::py_6_3_async_wait_for_data_uses_event_loop`,
`crates/py/python/tests/test_aio.py::py_6_3_async_take_returns_list_passthrough`,
`crates/py/python/tests/test_aio.py::py_6_3_async_waitset_wait_raises_timeout`

**Status:** done

### §6.4 ROS-2-pytest-Integration

**Spec:** §6.4 — Test-Baum `crates/py/python/tests/ros2/` mit
`ros2/conftest.py` (Skip, wenn `ROS_DISTRO` + `rclpy` +
`RMW_IMPLEMENTATION` fehlen) und `test_rmw_zerodds_interop.py` für
Standard-rclpy-Publish/Subscribe über das ZeroDDS-rmw.

**Repo:** `crates/py/python/tests/ros2/conftest.py` — markiert
ausschließlich die Fälle unterhalb `ros2/` als übersprungen, wenn
`ROS_DISTRO`, `ros2` im Pfad oder `rclpy` fehlen, und getrennt davon,
wenn `RMW_IMPLEMENTATION` nicht auf dem ZeroDDS-rmw steht;
`crates/py/python/tests/ros2/test_rmw_zerodds_interop.py` — sechs
Fälle über rclpy;
`crates/rmw-zerodds-shim/rmw_c/run_ros2_pytest.sh` — der
reproduzierbare Lauf, der die ABI-Schicht baut, sie in eine
ROS-2-Installation registriert und diesen Baum darauf ausführt.

Die Spec nennt den RMW-Namen `rmw_zerodds_shim`; der
Implementierungs-Identifier nach REP-2007 ist
`rmw_zerodds_cpp` (`crates/rmw-zerodds-shim/ament/package.xml`), und
danach prüft die `ros2/conftest.py`.

**Tests:** `crates/py/python/tests/ros2/test_rmw_zerodds_interop.py::test_rclpy_init_succeeds_with_zerodds_rmw`,
`crates/py/python/tests/ros2/test_rmw_zerodds_interop.py::test_rclpy_publish_subscribe_string_roundtrip`,
`crates/py/python/tests/ros2/test_rmw_zerodds_interop.py::test_rclpy_service_call_roundtrip`,
`crates/py/python/tests/ros2/test_rmw_zerodds_interop.py::test_rclpy_topic_graph_introspection`,
`crates/py/python/tests/ros2/test_rmw_zerodds_interop.py::test_rclpy_node_names_graph`,
`crates/py/python/tests/ros2/test_rmw_zerodds_interop.py::test_rclpy_endpoint_info_by_topic`

Auf einem Host ohne ROS 2 überspringen alle sechs mit der Begründung
aus der `ros2/conftest.py`; gemessen werden sie über
`run_ros2_pytest.sh` auf einer ROS-2-Installation, siehe
`docs/spec-coverage/ros2-rmw.md`.

**Status:** partial — Nicht in CI gelaufen: `test_rclpy_init_succeeds_with_zerodds_rmw`, `test_rclpy_publish_subscribe_string_roundtrip`, `test_rclpy_service_call_roundtrip`, `test_rclpy_topic_graph_introspection`, `test_rclpy_node_names_graph`, `test_rclpy_endpoint_info_by_topic`. Die rclpy-Tests unter `crates/py/python/tests/ros2/` sind im Job `integration-python` deklariert übersprungen. ROS 2 ist nicht im CI-Image (projector #5540; ROS 2 kommt mit RC9).

### §6.4 ROS-2-pytest-Integration — Lauf in CI

**Spec:** §6.4 — Test-Baum `crates/py/python/tests/ros2/` mit
`ros2/conftest.py` (Skip, wenn `ROS_DISTRO` + `rclpy` +
`RMW_IMPLEMENTATION` fehlen) und `test_rmw_zerodds_interop.py` für
Standard-rclpy-Publish/Subscribe über das ZeroDDS-rmw.

**Repo:** —

**Tests:** —

**Status:** `open` — Nicht in CI gelaufen: `test_rclpy_init_succeeds_with_zerodds_rmw`, `test_rclpy_publish_subscribe_string_roundtrip`, `test_rclpy_service_call_roundtrip`, `test_rclpy_topic_graph_introspection`, `test_rclpy_node_names_graph`, `test_rclpy_endpoint_info_by_topic`. Die rclpy-Tests unter `crates/py/python/tests/ros2/` sind im Job `integration-python` deklariert übersprungen. ROS 2 ist nicht im CI-Image (projector #5540; ROS 2 kommt mit RC9).

### §6.5 Status-Listener-Callbacks

**Spec:** §6.5 — PyClasses `DataWriterListener` (3 Slots) und
`DataReaderListener` (6 Slots), registriert über
`writer.set_listener(listener, mask)` /
`reader.set_listener(listener, mask)`.

**Repo:** `crates/py/src/listener.rs` (`PyDataWriterListener`,
`PyDataReaderListener`, `PyDataWriterListenerBridge`,
`PyDataReaderListenerBridge`) — drei Writer-Slots
(`on_offered_deadline_missed`, `on_liveliness_lost`,
`on_publication_matched`) und sechs Reader-Slots
(`on_data_available`, `on_sample_lost`, `on_sample_rejected`,
`on_requested_deadline_missed`, `on_liveliness_changed`,
`on_subscription_matched`). Die Brücke nimmt den GIL vor jedem
Aufruf; eine Exception im Callback wird gedruckt und nicht nach Rust
propagiert. `set_listener`/`clear_listener` liegen an den vier
Writer-/Reader-PyClasses in `crates/py/src/ffi.rs`.

**Tests:** `crates/py/python/tests/test_listener.py::py_6_5_writer_listener_constructible`,
`crates/py/python/tests/test_listener.py::py_6_5_reader_listener_constructible`,
`crates/py/python/tests/test_listener.py::py_6_5_set_listener_on_bytes_writer_offline`,
`crates/py/python/tests/test_listener.py::py_6_5_set_listener_on_bytes_reader_offline`,
`crates/py/python/tests/test_listener.py::py_6_5_set_listener_on_shape_writer_offline`,
`crates/py/python/tests/test_listener.py::py_1_2_11_set_listener_on_shape_reader_offline`

**Status:** done

### §6.6 ReadCondition / QueryCondition

**Spec:** §6.6 — PyClasses `ReadCondition` und `QueryCondition` über
die Rust-Conditions, Bitmask-Konstanten als
`zerodds.{sample_state,view_state,instance_state}`, SQL92-Filter im
Konstruktor validiert, `WaitSet.attach_read_condition` /
`attach_query_condition`.

**Repo:** `crates/py/src/conditions.rs` (`PyReadCondition`,
`PyQueryCondition`) über `zerodds_dcps::condition`;
`crates/py/python/zerodds/sample_state.py`,
`crates/py/python/zerodds/view_state.py`,
`crates/py/python/zerodds/instance_state.py` für die Bitmasken, die
`crates/py/src/ffi.rs` als Modul-Attribute aus
`zerodds_dcps::sample_info` setzt. Ein ungültiger SQL-Ausdruck wird im
Konstruktor als `RuntimeError` abgewiesen.

**Tests:** `crates/py/python/tests/test_read_conditions.py::py_6_6_sample_state_constants`,
`crates/py/python/tests/test_read_conditions.py::py_6_6_read_condition_modes`,
`crates/py/python/tests/test_read_conditions.py::py_6_6_query_condition_with_parameters`,
`crates/py/python/tests/test_read_conditions.py::py_6_6_query_condition_invalid_sql_raises`,
`crates/py/python/tests/test_read_conditions.py::py_6_6_query_condition_attaches_to_waitset`

**Status:** done

### §6.7 sphinx-Doc-Pfad

**Spec:** §6.7 — `crates/py/docs/conf.py` mit autodoc/napoleon/
viewcode/intersphinx, `autodoc_mock_imports` für den Build ohne
maturin, `crates/py/docs/api.rst` listet die PyClasses und die Module
`loader`, `topic`, `aio`, `sample_state`, `view_state`,
`instance_state`.

**Repo:** `crates/py/docs/conf.py` — die vier Extensions,
`autodoc_mock_imports = ["zerodds._core"]` und die Version aus dem
Workspace-Manifest statt als Literal; `crates/py/docs/api.rst` — jede
Klasse, die das Erweiterungsmodul exportiert, und die Module `loader`,
`topic`, `aio` und die drei State-Module;
`crates/py/docs/index.rst`, `crates/py/docs/quickstart.rst`,
`crates/py/docs/examples.rst`.

**Tests:** `crates/py/python/tests/test_docs.py::py_6_7_conf_py_declares_the_four_extensions_the_spec_names`,
`crates/py/python/tests/test_docs.py::py_6_7_api_rst_documents_every_spec_pyclass`,
`crates/py/python/tests/test_docs.py::py_6_7_api_rst_documents_every_pure_python_module`,
`crates/py/python/tests/test_docs.py::py_1_3_1_api_rst_documents_every_extension_class`,
`crates/py/python/tests/test_docs.py::py_6_7_toctree_entries_exist`,
`crates/py/python/tests/test_docs.py::py_6_7_conf_py_is_importable_and_names_the_workspace_version`

Die Tests prüfen den Bestand des Baums, nicht den `sphinx-build`-Lauf.

**Status:** done

## §7 Stabilität

**Spec:** §7 — semver-Politik, v1.0 stabil, Major-Bump für
Breaking-Changes.

**Repo:** —

**Tests:** —

**Status:** n/a (informative) — Versionierungszusage, keine Eigenschaft der Bindung.

## §8 Lizenz

**Spec:** §8 — Apache-2.0 (Workspace-Default).

**Repo:** —

**Tests:** —

**Status:** open — `crates/py/pyproject.toml` deklariert `license = { text = "Apache-2.0 OR MIT" }`, der Cargo-Workspace `Apache-2.0`; die Spec nennt Apache-2.0. Kein Test prüft die Angabe.

## §9 Referenzen

**Spec:** §9 — Liste von externen Specs (OMG DDS 1.4, XTypes 1.3,
PSM-Cxx 1.0) und internen Vendor-Specs (`zerodds-c-api-1.0`,
`zerodds-ffi-loader-1.0`, `zerodds-java-omgdds-1.0`) plus PyO3 und
PEP 384.

**Repo:** —

**Tests:** —

**Status:** n/a (informative) — Verweisliste.

---

## Audit-Status

40 done / 3 partial / 4 open / 0 blocked / 2 n/a (informative).

Test-Lauf: in CI, Krate-Ebene und Säulen-Jobs; die zitierten Tests mit dem letzten Ergebnis jedes Jobs in den Pipelines 8501 bis 9053 von `main` (`python3 ci/coverage_results.py --document zerodds-py-1.0.md`):

* `cargo nextest run --profile merge -p zerodds-py --all-targets` (Job `merge-rust-py`) — 1 Test grün.
* `python3 ci/run_integration.py integration-python` (Job `integration-python`) — 95 Tests grün.

96 zitierte Tests grün, 6 nicht grün.

Offene Punkte: `zerodds-py-1.0.open.md`.
