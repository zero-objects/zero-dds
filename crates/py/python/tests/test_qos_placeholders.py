"""Tests for §2.3 — the QoS argument of `create_*_writer` / `create_*_reader`.

DDS 1.4 §2.2.2.4.1.5 and §2.2.2.5.2.5: a DataWriter or DataReader is created
with a QoS value (taken as it is), with `DATAWRITER_QOS_DEFAULT` /
`DATAREADER_QOS_DEFAULT` (the default the Publisher or Subscriber holds at
the call; a `create_*` without QoS is the same), or with
`DATAWRITER_QOS_USE_TOPIC_QOS` / `DATAREADER_QOS_USE_TOPIC_QOS` (that default
with the Topic QoS copied over it). The runtime setting
`dcps.endpoint_qos_from_topic` (`ZERODDS_ENDPOINT_QOS_FROM_TOPIC`) makes the
default take the Topic QoS as well. The binding hands the argument to
`zerodds_dcps::EndpointQosArg::resolve`, the rule of the Rust API
(crates/dcps/tests/endpoint_qos_from_topic.rs).

A topic created without QoS has the Topic QoS of DDS (`TOPIC_QOS_DEFAULT`):
RELIABILITY BEST_EFFORT and HISTORY KEEP_LAST 1 (DDS 1.4 §2.2.3), where the
DataWriter default is RELIABLE; several tests read the Topic QoS by that
difference. A `TopicQos` with DEADLINE 3 s is the case of GitHub #71: the
period reaches an endpoint with `*_USE_TOPIC_QOS`, with `*_QOS_DEFAULT` only
under `dcps.endpoint_qos_from_topic`.
"""

from __future__ import annotations

import os
import subprocess
import sys
import textwrap

import pytest

import zerodds

from generated_modules import load_generated

pytestmark = pytest.mark.skipif(
    not getattr(zerodds, "_CORE_AVAILABLE", False),
    reason="zerodds._core not compiled — maturin develop needed",
)


def _offline(domain: int):
    return zerodds.DomainParticipantFactory.instance().create_participant_offline(domain)


def _keep_all_writer_qos() -> zerodds.DataWriterQos:
    qos = zerodds.DataWriterQos()
    qos.set_history("KeepAll", 0)
    return qos


def _reliable_keep_all_reader_qos() -> zerodds.DataReaderQos:
    qos = zerodds.DataReaderQos()
    qos.set_reliability("Reliable", 0.1)
    qos.set_history("KeepAll", 0)
    return qos


# ---------------------------------------------------------------------------
# The constants
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    "name",
    [
        "TOPIC_QOS_DEFAULT",
        "DATAWRITER_QOS_DEFAULT",
        "DATAWRITER_QOS_USE_TOPIC_QOS",
        "DATAREADER_QOS_DEFAULT",
        "DATAREADER_QOS_USE_TOPIC_QOS",
    ],
)
def py_2_3_placeholders_are_module_constants(name: str) -> None:
    """DDS 1.4 §2.3.3 — the four placeholders, in `zerodds` and `_core`."""
    constant = getattr(zerodds, name)
    assert isinstance(constant, zerodds.QosPlaceholder)
    assert constant.name == name
    assert repr(constant) == name
    assert getattr(zerodds._core, name) == constant
    assert name in zerodds.__all__


def py_2_3_placeholder_has_no_constructor() -> None:
    with pytest.raises(TypeError):
        zerodds.QosPlaceholder()


def _deadline_topic_qos(period_secs: float = 3.0) -> zerodds.TopicQos:
    qos = zerodds.TopicQos()
    qos.set_deadline(period_secs)
    return qos


# ---------------------------------------------------------------------------
# Topic
# ---------------------------------------------------------------------------


def py_2_2_topic_takes_a_topic_qos_or_the_participants_default() -> None:
    """§2.2.2.2.1.5 — `create_*_topic` with a `TopicQos` (as it is) or
    `TOPIC_QOS_DEFAULT` / no QoS (the default the participant holds,
    `set_default_topic_qos`, §2.2.2.2.1.24)."""
    p = _offline(341)
    default = p.get_default_topic_qos()
    assert default.reliability_kind() == "BestEffort"
    assert default.deadline_period_secs() == float("inf")
    assert default.data_representation() is None

    given = p.create_bytes_topic("TopicQosGiven", _deadline_topic_qos())
    assert given.get_qos().deadline_period_secs() == 3.0
    for topic in (
        p.create_shape_topic("Triangle", _deadline_topic_qos()),
        p.create_keyed_topic("TopicQosKeyed", _deadline_topic_qos()),
    ):
        assert topic.get_qos().deadline_period_secs() == 3.0

    durable = zerodds.TopicQos()
    durable.set_durability("TransientLocal")
    durable.set_reliability("Reliable", 0.1)
    durable.set_data_representation([2])
    durable.set_topic_data(b"meta")
    p.set_default_topic_qos(durable)
    for topic in (
        p.create_bytes_topic("TopicQosDefault"),
        p.create_bytes_topic("TopicQosDefault2", zerodds.TOPIC_QOS_DEFAULT),
    ):
        qos = topic.get_qos()
        assert qos.durability_kind() == "TransientLocal"
        assert qos.reliability_kind() == "Reliable"
        assert qos.data_representation() == [2]
        assert qos.topic_data() == b"meta"
    p.set_default_topic_qos(zerodds.TOPIC_QOS_DEFAULT)
    assert p.get_default_topic_qos().durability_kind() == "Volatile"

    with pytest.raises(ValueError, match="DATAWRITER_QOS_DEFAULT"):
        p.create_bytes_topic("TopicQosWrong", zerodds.DATAWRITER_QOS_DEFAULT)
    with pytest.raises(TypeError):
        p.create_bytes_topic("TopicQosWrong2", zerodds.DataWriterQos())
    inconsistent = zerodds.TopicQos()
    inconsistent.set_history("KeepLast", 0)
    with pytest.raises(RuntimeError):
        p.set_default_topic_qos(inconsistent)


def py_2_3_topic_deadline_reaches_an_endpoint_with_use_topic_qos() -> None:
    """GitHub #71 — a DEADLINE set on the topic alone reaches a writer or
    reader created with `*_USE_TOPIC_QOS`, not one created with
    `*_QOS_DEFAULT` (DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5; no runtime, so
    no `dcps.endpoint_qos_from_topic`). For a reader of a
    ContentFilteredTopic the Topic QoS is the related topic's."""
    p = _offline(342)
    topic = p.create_bytes_topic("DeadlineTopic", _deadline_topic_qos())
    cft = p.create_bytes_contentfilteredtopic("DeadlineFiltered", topic, lambda _b: True)
    pub = p.create_publisher()
    sub = p.create_subscriber()
    inf = float("inf")
    assert pub.create_bytes_writer(topic).get_qos().deadline_period_secs() == inf
    for writer in (
        pub.create_bytes_writer(topic, zerodds.DATAWRITER_QOS_DEFAULT),
        pub.create_bytes_writer_with_qos(topic, zerodds.DataWriterQos()),
    ):
        assert writer.get_qos().deadline_period_secs() == inf
    writer = pub.create_bytes_writer(topic, zerodds.DATAWRITER_QOS_USE_TOPIC_QOS)
    assert writer.get_qos().deadline_period_secs() == 3.0
    for reader in (
        sub.create_bytes_reader(topic),
        sub.create_bytes_reader(topic, zerodds.DATAREADER_QOS_DEFAULT),
        sub.create_bytes_reader_cft(cft),
    ):
        assert reader.get_qos().deadline_period_secs() == inf
    for reader in (
        sub.create_bytes_reader(topic, zerodds.DATAREADER_QOS_USE_TOPIC_QOS),
        sub.create_bytes_reader_cft(cft, zerodds.DATAREADER_QOS_USE_TOPIC_QOS),
    ):
        assert reader.get_qos().deadline_period_secs() == 3.0


# ---------------------------------------------------------------------------
# DataWriter
# ---------------------------------------------------------------------------


def py_2_3_writer_without_qos_takes_the_publishers_default() -> None:
    """§2.2.2.4.1.5 — no QoS and `DATAWRITER_QOS_DEFAULT` give the default
    the Publisher holds (`set_default_datawriter_qos`, §2.2.2.4.1.15)."""
    p = _offline(330)
    topic = p.create_bytes_topic("PlaceholderWriter")
    pub = p.create_publisher()
    assert pub.get_default_datawriter_qos().history_kind() == "KeepLast"
    pub.set_default_datawriter_qos(_keep_all_writer_qos())
    assert pub.get_default_datawriter_qos().history_kind() == "KeepAll"
    for writer in (
        pub.create_bytes_writer(topic),
        pub.create_bytes_writer(topic, None),
        pub.create_bytes_writer(topic, zerodds.DATAWRITER_QOS_DEFAULT),
        pub.create_bytes_writer_with_qos(topic, zerodds.DATAWRITER_QOS_DEFAULT),
    ):
        qos = writer.get_qos()
        assert qos.history_kind() == "KeepAll"
        assert qos.reliability_kind() == "Reliable"


def py_2_3_writer_with_a_qos_value_takes_it_as_it_is() -> None:
    """A `DataWriterQos()` is a value: the Publisher's default does not
    apply to it."""
    p = _offline(331)
    topic = p.create_bytes_topic("PlaceholderWriterValue")
    pub = p.create_publisher()
    pub.set_default_datawriter_qos(_keep_all_writer_qos())
    for writer in (
        pub.create_bytes_writer(topic, zerodds.DataWriterQos()),
        pub.create_bytes_writer_with_qos(topic, zerodds.DataWriterQos()),
    ):
        assert writer.get_qos().history_kind() == "KeepLast"
        assert writer.get_qos().history_depth() == 1


def py_2_3_writer_use_topic_qos_copies_the_topic_qos() -> None:
    """§2.2.2.4.1.5 — `DATAWRITER_QOS_USE_TOPIC_QOS`: the Publisher's
    default with the Topic QoS copied over it (`copy_from_topic_qos`)."""
    p = _offline(332)
    pub = p.create_publisher()
    pub.set_default_datawriter_qos(_keep_all_writer_qos())
    use_topic = zerodds.DATAWRITER_QOS_USE_TOPIC_QOS
    for writer in (
        pub.create_bytes_writer(p.create_bytes_topic("UseTopicBytes"), use_topic),
        pub.create_bytes_writer_with_qos(p.create_bytes_topic("UseTopicBytes2"), use_topic),
        pub.create_shape_writer(p.create_shape_topic("Square"), use_topic),
        pub.create_keyed_writer(p.create_keyed_topic("UseTopicKeyed"), use_topic),
    ):
        qos = writer.get_qos()
        # The Topic's RELIABILITY and HISTORY, not the writer default's.
        assert qos.reliability_kind() == "BestEffort"
        assert qos.history_kind() == "KeepLast"


def py_2_3_writer_qos_refuses_a_reader_placeholder_and_other_objects() -> None:
    p = _offline(333)
    topic = p.create_bytes_topic("PlaceholderWrong")
    pub = p.create_publisher()
    with pytest.raises(ValueError, match="DATAREADER_QOS_DEFAULT"):
        pub.create_bytes_writer(topic, zerodds.DATAREADER_QOS_DEFAULT)
    with pytest.raises(ValueError, match="DATAREADER_QOS_USE_TOPIC_QOS"):
        pub.create_bytes_writer_with_qos(topic, zerodds.DATAREADER_QOS_USE_TOPIC_QOS)
    with pytest.raises(TypeError):
        pub.create_bytes_writer(topic, zerodds.DataReaderQos())
    with pytest.raises(TypeError):
        pub.create_bytes_writer(topic, "DATAWRITER_QOS_DEFAULT")


def py_2_3_set_default_datawriter_qos_resets_with_the_placeholder() -> None:
    """§2.2.2.4.1.15 — `DATAWRITER_QOS_DEFAULT` goes back to "the values
    that would be used if the set_default_datawriter_qos operation had never
    been called"; `DATAWRITER_QOS_USE_TOPIC_QOS` names no QoS there."""
    p = _offline(334)
    pub = p.create_publisher()
    pub.set_default_datawriter_qos(_keep_all_writer_qos())
    pub.set_default_datawriter_qos(zerodds.DATAWRITER_QOS_DEFAULT)
    assert pub.get_default_datawriter_qos().history_kind() == "KeepLast"
    with pytest.raises(ValueError, match="DATAWRITER_QOS_USE_TOPIC_QOS"):
        pub.set_default_datawriter_qos(zerodds.DATAWRITER_QOS_USE_TOPIC_QOS)
    inconsistent = zerodds.DataWriterQos()
    inconsistent.set_history("KeepLast", 0)
    with pytest.raises(RuntimeError):
        pub.set_default_datawriter_qos(inconsistent)


def py_2_3_get_default_datawriter_qos_is_a_copy() -> None:
    p = _offline(335)
    pub = p.create_publisher()
    copy = pub.get_default_datawriter_qos()
    copy.set_history("KeepAll", 0)
    assert pub.get_default_datawriter_qos().history_kind() == "KeepLast"


# ---------------------------------------------------------------------------
# DataReader
# ---------------------------------------------------------------------------


def py_2_3_reader_without_qos_takes_the_subscribers_default() -> None:
    """§2.2.2.5.2.5 — no QoS and `DATAREADER_QOS_DEFAULT` give the default
    the Subscriber holds (`set_default_datareader_qos`, §2.2.2.5.2.15)."""
    p = _offline(336)
    topic = p.create_bytes_topic("PlaceholderReader")
    sub = p.create_subscriber()
    assert sub.get_default_datareader_qos().reliability_kind() == "BestEffort"
    sub.set_default_datareader_qos(_reliable_keep_all_reader_qos())
    for reader in (
        sub.create_bytes_reader(topic),
        sub.create_bytes_reader(topic, zerodds.DATAREADER_QOS_DEFAULT),
        sub.create_bytes_reader_with_qos(topic, zerodds.DATAREADER_QOS_DEFAULT),
        sub.create_shape_reader(p.create_shape_topic("Circle")),
        sub.create_keyed_reader(p.create_keyed_topic("PlaceholderKeyed")),
    ):
        qos = reader.get_qos()
        assert qos.reliability_kind() == "Reliable"
        assert qos.history_kind() == "KeepAll"
    value = sub.create_bytes_reader(topic, zerodds.DataReaderQos())
    assert value.get_qos().reliability_kind() == "BestEffort"
    sub.set_default_datareader_qos(zerodds.DATAREADER_QOS_DEFAULT)
    assert sub.get_default_datareader_qos().reliability_kind() == "BestEffort"


def py_2_3_reader_use_topic_qos_copies_the_topic_qos() -> None:
    p = _offline(337)
    topic = p.create_bytes_topic("PlaceholderReaderTopic")
    sub = p.create_subscriber()
    sub.set_default_datareader_qos(_reliable_keep_all_reader_qos())
    for reader in (
        sub.create_bytes_reader(topic, zerodds.DATAREADER_QOS_USE_TOPIC_QOS),
        sub.create_bytes_reader_with_qos(topic, zerodds.DATAREADER_QOS_USE_TOPIC_QOS),
    ):
        qos = reader.get_qos()
        assert qos.reliability_kind() == "BestEffort"
        assert qos.history_kind() == "KeepLast"
    with pytest.raises(ValueError, match="DATAWRITER_QOS_DEFAULT"):
        sub.create_bytes_reader(topic, zerodds.DATAWRITER_QOS_DEFAULT)
    with pytest.raises(ValueError, match="DATAREADER_QOS_USE_TOPIC_QOS"):
        sub.set_default_datareader_qos(zerodds.DATAREADER_QOS_USE_TOPIC_QOS)


def py_2_3_reader_of_a_content_filtered_topic_takes_the_related_topic() -> None:
    """§2.2.2.5.2.5 — for a ContentFilteredTopic the Topic QoS is its
    related Topic's; without QoS the Subscriber's default."""
    p = _offline(338)
    related = p.create_bytes_topic("PlaceholderRelated")
    cft = p.create_bytes_contentfilteredtopic("PlaceholderFiltered", related, lambda _b: True)
    sub = p.create_subscriber()
    sub.set_default_datareader_qos(_reliable_keep_all_reader_qos())
    by_default = sub.create_bytes_reader_cft(cft)
    assert by_default.get_qos().reliability_kind() == "Reliable"
    with_topic = sub.create_bytes_reader_cft(cft, zerodds.DATAREADER_QOS_USE_TOPIC_QOS)
    assert with_topic.get_qos().reliability_kind() == "BestEffort"
    with_topic = sub.create_bytes_reader_cft_with_qos(cft, zerodds.DATAREADER_QOS_USE_TOPIC_QOS)
    assert with_topic.get_qos().history_kind() == "KeepLast"


# ---------------------------------------------------------------------------
# Descriptor writer and reader (IdlTopic)
# ---------------------------------------------------------------------------


def py_6_1_descriptor_endpoints_resolve_the_qos_and_keep_their_representation() -> None:
    """§6.1 — `IdlTopic.create_writer` / `create_reader` take the QoS
    argument of §2.3; DATA_REPRESENTATION stays the one the descriptor's
    codec implements, over the default and the Topic QoS."""
    descriptors = load_generated("idltopic_gen").ZD_TOPIC_DESCRIPTORS
    descriptor = descriptors["sensor_msgs::msg::Reading"]
    p = _offline(339)
    topic = zerodds.IdlTopic(p, "PlaceholderIdl", descriptor, _deadline_topic_qos())
    assert topic.get_qos().deadline_period_secs() == 3.0
    pub = p.create_publisher()
    pub.set_default_datawriter_qos(_keep_all_writer_qos())
    sub = p.create_subscriber()
    sub.set_default_datareader_qos(_reliable_keep_all_reader_qos())
    representation = [descriptor.representation]

    writer = topic.create_writer(pub).get_qos()
    assert writer.history_kind() == "KeepAll"
    assert writer.data_representation() == representation
    writer = topic.create_writer(pub, zerodds.DATAWRITER_QOS_USE_TOPIC_QOS).get_qos()
    assert writer.reliability_kind() == "BestEffort"
    assert writer.deadline_period_secs() == 3.0
    assert writer.data_representation() == representation
    writer = topic.create_writer(pub, zerodds.DataWriterQos()).get_qos()
    assert writer.history_kind() == "KeepLast"
    assert writer.data_representation() == representation

    reader = topic.create_reader(sub).get_qos()
    assert reader.reliability_kind() == "Reliable"
    assert reader.data_representation() == representation
    reader = topic.create_reader(sub, zerodds.DATAREADER_QOS_USE_TOPIC_QOS).get_qos()
    assert reader.reliability_kind() == "BestEffort"
    assert reader.deadline_period_secs() == 3.0
    assert reader.data_representation() == representation


# ---------------------------------------------------------------------------
# dcps.endpoint_qos_from_topic
# ---------------------------------------------------------------------------

_FROM_TOPIC_SCRIPT = textwrap.dedent("""
    import os, sys
    import zerodds
    factory = zerodds.DomainParticipantFactory.instance()
    live = factory.create_participant_fast(int(os.environ["TEST_DOMAIN"]))
    offline = factory.create_participant_offline(340)
    out = []
    for p in (live, offline):
        topic_qos = zerodds.TopicQos()
        topic_qos.set_deadline(3.0)
        topic = p.create_bytes_topic("FromTopic", topic_qos)
        cft = p.create_bytes_contentfilteredtopic("FromTopicFiltered", topic, lambda _b: True)
        pub = p.create_publisher()
        sub = p.create_subscriber()
        reliable = zerodds.DataReaderQos()
        reliable.set_reliability("Reliable", 0.1)
        sub.set_default_datareader_qos(reliable)
        endpoints = [
            pub.create_bytes_writer(topic),
            pub.create_bytes_writer(topic, zerodds.DATAWRITER_QOS_DEFAULT),
            pub.create_bytes_writer(topic, zerodds.DataWriterQos()),
            pub.create_bytes_writer(topic, zerodds.DATAWRITER_QOS_USE_TOPIC_QOS),
            sub.create_bytes_reader(topic),
            sub.create_bytes_reader(topic, reliable),
            sub.create_bytes_reader_cft(cft),
        ]
        qos = [e.get_qos() for e in endpoints]
        out.append(",".join(f"{q.reliability_kind()}/{q.deadline_period_secs()}" for q in qos))
    sys.stdout.write(";".join(out))
""")

# The columns of a line of `_FROM_TOPIC_SCRIPT`, RELIABILITY/DEADLINE in
# seconds of: a writer without QoS, with DATAWRITER_QOS_DEFAULT, with
# DataWriterQos(), with DATAWRITER_QOS_USE_TOPIC_QOS; a reader without QoS
# (the Subscriber's default is RELIABLE), with a RELIABLE DataReaderQos, of
# the ContentFilteredTopic without QoS. The topic has DEADLINE 3 s and
# RELIABILITY BEST_EFFORT.
_TOPIC = "BestEffort/3.0"
_DEFAULT = "Reliable/inf"


def _from_topic_run(domain: int, setting: str | None) -> list[list[str]]:
    env = {**os.environ, "TEST_DOMAIN": str(domain)}
    env.pop("ZERODDS_ENDPOINT_QOS_FROM_TOPIC", None)
    if setting is not None:
        env["ZERODDS_ENDPOINT_QOS_FROM_TOPIC"] = setting
    done = subprocess.run(
        [sys.executable, "-c", _FROM_TOPIC_SCRIPT],
        env=env,
        capture_output=True,
        timeout=30,
        check=False,
    )
    assert done.returncode == 0, done.stderr.decode(errors="replace")
    return [line.split(",") for line in done.stdout.decode().split(";")]


@pytest.mark.parametrize("setting", ["1", "true"])
def py_2_3_endpoint_qos_from_topic_makes_the_default_take_the_topic_qos(
    leased_domain: int, setting: str
) -> None:
    """GitHub #71 — with `ZERODDS_ENDPOINT_QOS_FROM_TOPIC` the default of a
    participant with a runtime takes the Topic QoS (DEADLINE 3 s,
    BEST_EFFORT), also for the reader of the ContentFilteredTopic; a value
    is taken as it is; an offline participant has no runtime and no
    setting. Each case runs in a process of its own: the setting is read
    from the environment when the participant is created."""
    live, offline = _from_topic_run(leased_domain, setting)
    assert live == [_TOPIC, _TOPIC, _DEFAULT, _TOPIC, _TOPIC, _DEFAULT, _TOPIC]
    assert offline == [_DEFAULT, _DEFAULT, _DEFAULT, _TOPIC, _DEFAULT, _DEFAULT, _DEFAULT]


def py_2_3_without_endpoint_qos_from_topic_the_default_stays(leased_domain: int) -> None:
    """GitHub #71 — without the setting the DEADLINE of the topic reaches
    only the writer with DATAWRITER_QOS_USE_TOPIC_QOS."""
    live, offline = _from_topic_run(leased_domain, None)
    assert live == [_DEFAULT, _DEFAULT, _DEFAULT, _TOPIC, _DEFAULT, _DEFAULT, _DEFAULT]
    assert offline == live
