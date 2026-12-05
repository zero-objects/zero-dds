# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- `AsyncSubscriber::create_datareader_cft` creates the reader through
  `Subscriber::create_datareader_with_cft`: it announces the filter in its
  SEDP subscription (`PID_CONTENT_FILTER_PROPERTY`, DDSI-RTPS 2.5 §9.6.3.4)
  and holds the ContentFilteredTopic, so that `delete_contentfilteredtopic`
  refuses while the reader exists (DDS 1.4 §2.2.2.2.1.8). It created a
  reader on the related topic with a filter of its own, which announced
  nothing and held nothing. On a ContentFilteredTopic of a registered
  filter class (`create_contentfilteredtopic_with_class`) it delivered no
  sample at all: `evaluate` answers `BadParameter` for such a class, which
  the reader took as "filtered out".
- `spawn_in_tokio` and `spawn_in_tokio_with_qos` read the runtime settings
  from the standard paths (`RuntimeConfig::from_standard_paths`), as
  `DomainParticipantFactory::create_participant` does. They started from
  `RuntimeConfig::default()`, and no setting of the deployment reached the
  participant. Now a system file that does not load fails the call with
  `DdsError::Configuration`, and `ZERODDS_*` variables apply;
  `spawn_in_tokio_with_config(domain, qos, RuntimeConfig::default(), handle)`
  keeps the former behaviour. Test: `tests/spawn_in_tokio_settings.rs`.
- `AsyncDataWriter::write`, `dispose` and `unregister_instance` no longer
  block the executor's thread when the RELIABLE writer has no room in its
  RESOURCE_LIMITS: the sync call ran on that thread and waited on its
  condition variable up to `max_blocking_time` (without end for an INFINITE
  one), and the retry loop of zerodds-async-1.0 §5 was entered only on
  `OutOfResources`, which a RELIABLE writer with `max_blocking_time` above 0
  does not return. The sync call now runs under
  `zerodds_dcps::runtime::without_waiting_for_room`; where it would wait, the
  future suspends and tries again until `max_blocking_time` has passed, then
  `Timeout`. `OutOfResources`, where waiting cannot help (BEST_EFFORT, a
  `max_blocking_time` of 0), is passed on at once, as the sync write does.

### Changed

- **BREAKING (type inference only):** the QoS arguments are those of the
  sync API (GitHub #75, PR #78):
  `AsyncPublisher::create_datawriter` takes
  `impl Into<EndpointQosArg<DataWriterQos>>`; `AsyncSubscriber::
  create_datareader`, `create_datareader_filtered` and
  `create_datareader_cft` take `impl Into<EndpointQosArg<DataReaderQos>>`;
  `AsyncDomainParticipant::create_topic`, `create_publisher`,
  `create_subscriber`, `AsyncDomainParticipantFactory::
  create_participant_with_qos` and `spawn_in_tokio_with_qos` take
  `impl Into<QosArg<…>>`. `*_QOS_DEFAULT`, `*_QOS_USE_TOPIC_QOS` and
  `dcps.endpoint_qos_from_topic` reach async endpoints as sync ones; a
  value was taken as it is and kept them out. A QoS value compiles as
  before; an argument whose type was inferred from the parameter
  (`Default::default()`, `x.into()`) no longer names one type. Migration:
  name it (`DataWriterQos::default()`). Cargo's SemVer rules count such a
  generalisation as minor with this inference caveat; it is marked here
  because this crate promises no breaking change before 2.0.0. Test:
  `tests/endpoint_qos_from_topic.rs`.
- `AsyncDataReader::publication_matched_stream` → `subscription_matched_stream`, and the type `PublicationMatchedStream` → `SubscriptionMatchedStream`. The reader-side stream always yielded `SubscriptionMatchedStatus` (DDS 1.4 §2.2.4.1 SUBSCRIPTION_MATCHED); the name now says so.
- `AsyncDataWriter::write` no longer reads `DataWriter::qos()` on the uncontended path. The QoS getter clones the whole policy set, which cost about 13 % per write and put the crate over the 5 % budget of `zerodds-async-1.0` §9.1. The reliability budget is read once, on the first `OutOfResources`. Measured ratio async/sync afterwards: 1.02.

### Added

- `AsyncDomainParticipantFactory::create_participant_with_config` and,
  with `tokio-glue`, `spawn_in_tokio_with_config`: a participant with a
  `RuntimeConfig` of the caller, as
  `DomainParticipantFactory::create_participant_with_config`.
- Re-exports of `EndpointQosArg`, `QosArg`, `runtime::RuntimeConfig` and
  the QoS constants of DDS 1.4 §2.3.3 (`PARTICIPANT_QOS_DEFAULT`,
  `TOPIC_QOS_DEFAULT`, `PUBLISHER_QOS_DEFAULT`, `SUBSCRIBER_QOS_DEFAULT`,
  `DATAWRITER_QOS_DEFAULT`, `DATAREADER_QOS_DEFAULT`,
  `DATAWRITER_QOS_USE_TOPIC_QOS`, `DATAREADER_QOS_USE_TOPIC_QOS`).
- `AsyncDataWriter::publication_matched_stream() -> PublicationMatchedStream<T>` — `Stream<Item = PublicationMatchedStatus>`, the writer-side listener bridge of `zerodds-async-1.0` §6.2.
- `PublicationMatchedStatus` re-export.

## [1.0.0-rc.1] — 2026-05-06

Initial release materialization of the `zerodds-dcps-async` crate.

### Spec references

- **`docs/specs/zerodds-async-1.0.md`** §1–§9 — complete async wrapper API: §2 (newtypes), §3 (stream semantics + Reader-Slot waker), §5 (backpressure retry), §6 (listener bridge: `data_available_stream`/`publication_matched_stream`), §7 (error mapping), §8 (test strategy), §9 (performance targets).
- **OMG DDS 1.4** §2.2.2.4 (DataWriter) + §2.2.2.5 (DataReader) — mirrored sync API. §2.2.4.1 SUBSCRIPTION_MATCHED — status struct emitted by the `PublicationMatchedStream`.

### Public API

- `AsyncDomainParticipantFactory` — singleton wrapper around `DomainParticipantFactory`. `instance()`, `create_participant_offline`, `create_participant`, `create_participant_with_qos`.
- `AsyncDomainParticipant` — topic/publisher/subscriber creation; shares Arc state with the sync counterpart.
- `AsyncPublisher` / `AsyncDataWriter<T>` — `write(&sample).await`, `register_instance`, `dispose`, `unregister_instance`, `wait_for_matched_subscription(min_count, timeout).await`, `matched_subscription_count`, `qos`, `as_sync`.
- `AsyncSubscriber` / `AsyncDataReader<T>` — `take(timeout).await`, `take_stream() -> SampleStream<T>`, `wait_for_matched_publication`, `matched_publication_count`, `data_available_stream() -> DataAvailableStream<T>`, `publication_matched_stream() -> PublicationMatchedStream<T>`, `qos`, `as_sync`.
- Streams: `SampleStream<T>`, `DataAvailableStream<T>`, `PublicationMatchedStream<T>` — all implement `futures_core::Stream`.
- Re-exports: `DataReaderQos`, `DataWriterQos`, `DdsError`, `DdsType`, `DomainParticipantQos`, `InstanceHandle`, `PublisherQos`, `Result`, `SubscriberQos`, `Topic`, `TopicQos`, `SubscriptionMatchedStatus`.

### Implementation

`AsyncDataWriter::write` is a Future form over `DataWriter::write` with a yield-based retry loop: on `OutOfResources` (queue full + Reliable + `max_blocking_time > 0`) the Future suspends via `yield_for(2 ms)` and retries until drain or deadline. Instead of `Condvar::wait_timeout` (sync path), the caller task stays cancelable.

`SampleStream::poll_next` registers in live mode with `register_user_reader_waker` on the `DcpsRuntime` — the waker fires directly on `sample_tx.send` (no polling). In offline mode a detached-thread sleep serves as the polling fallback. Buffered samples are yielded one per poll.

`DataAvailableStream::poll_next` calls the non-consuming `DataReader::read()` (DDS 1.4 §2.2.2.5.3.5) and compares the sample count against the one at the last emission. Rising count → emit `()` event. Samples stay in the reader cache; the caller must consume them separately via `take()`/`take_stream`. Live-mode wake via `register_user_reader_waker`, offline-mode polling as fallback.

`PublicationMatchedStream::poll_next` watches `matched_publication_count` and emits, per change, a `SubscriptionMatchedStatus` snapshot with synthesized `total_count`/`current_count`/`*_change` fields (reader-side counter, since the sync path does not expose a direct `subscription_matched_status()` getter).

`yield_for` is runtime-agnostic: without the `tokio-glue` feature it spawns a detached thread that wakes the waker after expiry; with `tokio-glue` it uses `tokio::time::sleep`.

### Architecture

- **Layer:** 4 (Core Services).
- **Dependencies (in):** `zerodds-dcps`, `zerodds-qos`, `futures-core`. Optional: `tokio` (feature `tokio-glue`).
- **Dependents (out):** end-user applications that want to consume DDS via the async path; bridges (mqtt-/coap-/grpc-bridge) where the async form is natural for the respective bridge backend.
- **Feature flags:** `std` (default), `tokio-glue`.

### Stability

All `pub` items are RC1-stable; breaking changes require a major bump to `2.0.0`.
