// The bench setup may use expect() (no no-panic contract) and
// does not require missing_docs on helper items.
#![allow(clippy::expect_used, missing_docs)]

//! Bench: async vs sync write latency.
//!
//! Spec §9.1 performance target: write().await ≤ 5 % overhead versus
//! sync write. This bench measures both variants in an
//! offline participant (no UDP, so pure API overhead).
//!
//! Run: `cargo bench -p zerodds-dcps-async --bench write_async_vs_sync`

use std::time::Duration;

use criterion::{Criterion, black_box, criterion_group, criterion_main};

use zerodds_dcps::{
    DataWriterQos, DomainParticipantFactory, DomainParticipantQos, PublisherQos, RawBytes, TopicQos,
};
use zerodds_dcps_async::AsyncDomainParticipantFactory;

/// The writer QoS this bench measures with.
///
/// `RESOURCE_LIMITS.max_samples` is 1000 by default, and an offline
/// writer keeps everything it is handed — nothing takes samples off, so
/// a criterion loop reaches the limit inside the warm-up. RELIABLE then
/// does what it is supposed to do: it blocks for `max_blocking_time`
/// and answers `Timeout`, which is how this bench failed before a
/// single sample was timed. `LENGTH_UNLIMITED` is no limit (DDS 1.4
/// §2.2.3.19); `0`, which this bench took for it, is refused with
/// `BadParameter` since check_history_and_limits holds every limit to at
/// least 1 (projector arc 37, weekly run 10304, job 243468). The loop
/// drains in batches so the queue does not grow without bound either.
///
/// What is measured does not change: the call path of `write`.
fn bench_writer_qos() -> DataWriterQos {
    let mut qos = DataWriterQos::default();
    qos.resource_limits.max_samples = zerodds_qos::policies::resource_limits::LENGTH_UNLIMITED;
    qos
}

fn bench_sync_write(c: &mut Criterion) {
    let factory = DomainParticipantFactory::instance();
    let p = factory.create_participant_offline(99, DomainParticipantQos::default());
    let topic = p
        .create_topic::<RawBytes>("BenchSync", TopicQos::default())
        .expect("topic");
    let pubr = p.create_publisher(PublisherQos::default());
    let writer = pubr
        .create_datawriter::<RawBytes>(&topic, bench_writer_qos())
        .expect("writer");

    // The offline writer keeps what it is handed in a queue, and
    // `RESOURCE_LIMITS.max_samples` is 1000 by default. A criterion loop
    // reaches that within the warm-up, and then RELIABLE does what it is
    // supposed to do: it blocks for `max_blocking_time` and answers
    // `Timeout`. That is the writer behaving correctly, and it made this
    // bench fail with `write: Timeout` before a single sample was timed.
    //
    // A live writer has a reader taking samples off. Here nothing does,
    // so the loop takes them off itself, in batches, and the drain stays
    // out of the measured span.
    c.bench_function("sync_write_64_bytes", |b| {
        let payload = RawBytes::new(vec![0xAA; 64]);
        let mut written = 0_usize;
        b.iter(|| {
            writer.write(black_box(&payload)).expect("write");
            written += 1;
            if written >= 500 {
                written = 0;
                black_box(writer.__drain_pending());
            }
        });
    });
}

fn bench_async_write(c: &mut Criterion) {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("rt");

    let factory = AsyncDomainParticipantFactory::instance();
    let p = factory.create_participant_offline(99);
    let topic = p
        .create_topic::<RawBytes>("BenchAsync", TopicQos::default())
        .expect("topic");
    let pubr = p.create_publisher(PublisherQos::default());
    let writer = pubr
        .create_datawriter::<RawBytes>(&topic, bench_writer_qos())
        .expect("writer");

    // Same reason as the sync half above.
    c.bench_function("async_write_64_bytes", |b| {
        let payload = RawBytes::new(vec![0xAA; 64]);
        let mut written = 0_usize;
        b.iter(|| {
            rt.block_on(async { writer.write(black_box(&payload)).await.expect("write") });
            written += 1;
            if written >= 500 {
                written = 0;
                black_box(writer.as_sync().__drain_pending());
            }
        });
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default().measurement_time(Duration::from_secs(3));
    targets = bench_sync_write, bench_async_write
}
criterion_main!(benches);
