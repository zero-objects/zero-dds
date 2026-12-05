// SPDX-License-Identifier: Apache-2.0
package org.omg.dds;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.omg.dds.core.ServiceEnvironment;
import org.omg.dds.core.policy.DataRepresentation;
import org.omg.dds.core.policy.DestinationOrder;
import org.omg.dds.core.policy.Durability;
import org.omg.dds.core.policy.History;
import org.omg.dds.core.policy.Liveliness;
import org.omg.dds.core.policy.Ownership;
import org.omg.dds.core.policy.PolicyFactory;
import org.omg.dds.core.policy.Reliability;
import org.omg.dds.core.policy.TypeConsistencyEnforcement;
import org.omg.dds.domain.DomainParticipant;
import org.omg.dds.domain.DomainParticipantFactory;
import org.omg.dds.pub.DataWriter;
import org.omg.dds.pub.DataWriterQos;
import org.omg.dds.pub.Publisher;
import org.omg.dds.sub.DataReader;
import org.omg.dds.sub.DataReaderQos;
import org.omg.dds.sub.Subscriber;
import org.omg.dds.topic.ContentFilteredTopic;
import org.omg.dds.topic.MultiTopic;
import org.omg.dds.topic.Topic;
import org.omg.dds.topic.TopicQos;
import org.zerodds.ServiceEnvironmentImpl;
import org.zerodds.core.qos.DataReaderQosImpl;
import org.zerodds.core.qos.DataWriterQosImpl;
import org.zerodds.core.qos.EndpointQos;
import org.zerodds.core.qos.TopicQosImpl;
import org.zerodds.internal.InProcessBus;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.TimeUnit;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * The QoS of a DataWriter or DataReader created without one (DDS 1.4 §2.2.2.4.1.5,
 * §2.2.2.5.2.5): the default of the Publisher or Subscriber, and with the setting
 * {@code dcps.endpoint_qos_from_topic} that default with the Topic QoS copied over it; and
 * {@code copy_from_topic_qos} (§2.2.2.4.1.17, §2.2.2.5.2.17) with the policies of the rule of the
 * Rust runtime ({@code crates/dcps/src/qos.rs}). Domain ids 1660 to 1679.
 */
class EndpointQosFromTopicTest {

    private static int dom = 1660;

    private static int nextDom() {
        return dom++;
    }

    private static final short XCDR = DataRepresentation.Id.XCDR_DATA_REPRESENTATION;
    /** XCDR2_DATA_REPRESENTATION (DDS-XTypes 1.3 §7.6.3.1.1); DDS-Java-PSM 1.0 names XCDR and XML only. */
    private static final short XCDR2 = 2;

    /** A bean with the members the filter and the MultiTopic read. */
    public static final class Reading {
        private final String sensor;
        private final double value;

        public Reading(String sensor, double value) {
            this.sensor = sensor;
            this.value = value;
        }

        public String getSensor() {
            return sensor;
        }

        public double getValue() {
            return value;
        }
    }

    @BeforeEach
    void setUp() {
        InProcessBus.instance().reset();
    }

    @AfterEach
    void tearDown() {
        InProcessBus.instance().reset();
    }

    /**
     * A participant of an environment of its own whose map has {@code setting} for
     * {@code zerodds.dcps.endpoint_qos_from_topic} (DDS-Java-PSM 1.0 §7.3.1: the name-value
     * pairs of {@code ServiceEnvironment.createInstance}).
     */
    private static DomainParticipant participant(Object setting) {
        Map<String, Object> map = new HashMap<>();
        map.put(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, setting);
        ServiceEnvironment env = new ServiceEnvironmentImpl(map);
        return DomainParticipantFactory.getInstance(env).createParticipant(nextDom());
    }

    private static PolicyFactory pf(DomainParticipant participant) {
        return participant.getEnvironment().getSPI().getPolicyFactory();
    }

    /** A Topic QoS whose DEADLINE, DURABILITY, RELIABILITY and DATA_REPRESENTATION are not the defaults. */
    private static TopicQos topicQos(DomainParticipant participant) {
        PolicyFactory pf = pf(participant);
        return TopicQosImpl.defaults(participant.getEnvironment())
                .withPolicy(pf.Deadline().withPeriod(7, TimeUnit.SECONDS))
                .withPolicy(pf.Durability().withTransientLocal())
                .withPolicy(pf.Reliability().withReliable())
                .withPolicy(pf.Representation().withValue(XCDR2, XCDR));
    }

    private static Topic<Reading> topic(DomainParticipant participant) {
        return participant.createTopic("Reading", Reading.class, topicQos(participant), null, null);
    }

    @Test
    void javapsm_2_without_the_setting_a_writer_and_a_reader_created_without_qos_have_the_default_of_their_factory()
            throws Exception {
        DomainParticipant participant = participant(Boolean.FALSE);
        try {
            Topic<Reading> topic = topic(participant);
            Publisher publisher = participant.createPublisher();
            Subscriber subscriber = participant.createSubscriber();
            DataWriterQos writerDefault = DataWriterQosImpl.defaults(participant.getEnvironment())
                    .withPolicy(pf(participant).OwnershipStrength().withValue(5));
            publisher.setDefaultDataWriterQos(writerDefault);

            DataWriter<Reading> writer = publisher.createDataWriter(topic);
            assertEquals(writerDefault, writer.getQos());
            assertTrue(writer.getQos().getDeadline().getPeriod().isInfinite());
            DataReader<Reading> reader = subscriber.createDataReader(topic);
            assertEquals(subscriber.getDefaultDataReaderQos(), reader.getQos());
            assertEquals(Durability.Kind.VOLATILE, reader.getQos().getDurability().getKind());
        } finally {
            participant.close();
        }
    }

    @Test
    void javaomgdds_2_4_with_endpoint_qos_from_topic_a_writer_created_without_qos_has_the_topic_qos_over_the_publisher_default()
            throws Exception {
        DomainParticipant participant = participant(Boolean.TRUE);
        try {
            Topic<Reading> topic = topic(participant);
            Publisher publisher = participant.createPublisher();
            DataWriterQos writerDefault = DataWriterQosImpl.defaults(participant.getEnvironment())
                    .withPolicy(pf(participant).OwnershipStrength().withValue(5))
                    .withPolicy(pf(participant).Deadline().withPeriod(3, TimeUnit.SECONDS));
            publisher.setDefaultDataWriterQos(writerDefault);

            DataWriter<Reading> writer = publisher.createDataWriter(topic);
            DataWriterQos qos = writer.getQos();
            // the Topic's policies replace those of the default
            assertEquals(7, qos.getDeadline().getPeriod().getDuration(TimeUnit.SECONDS));
            assertEquals(Durability.Kind.TRANSIENT_LOCAL, qos.getDurability().getKind());
            assertEquals(Reliability.Kind.RELIABLE, qos.getReliability().getKind());
            // DDS-XTypes 1.3 §7.6.3.1.1: the first element applies to writers
            assertEquals(List.of(XCDR2), qos.getRepresentation().getValue());
            // a policy only a writer has stays that of the default
            assertEquals(5, qos.getOwnershipStrength().getValue());
            // DATAWRITER_QOS_USE_TOPIC_QOS in DDS-Java-PSM 1.0: the pattern at Publisher.createDataWriter
            assertEquals(publisher.copyFromTopicQos(publisher.getDefaultDataWriterQos(), topic.getQos()), qos);
            // the ZeroDDS form with a codec of its own resolves the same way
            org.zerodds.cdr.TopicTypeSupport<Reading> codec =
                    org.zerodds.cdr.TypeSupportResolver.resolve(Reading.class);
            assertEquals(qos, Qos.writer(publisher, topic, codec).getQos());
        } finally {
            participant.close();
        }
    }

    @Test
    void javaomgdds_2_5_with_endpoint_qos_from_topic_a_reader_created_without_qos_has_the_topic_qos_over_the_subscriber_default()
            throws Exception {
        DomainParticipant participant = participant(Boolean.TRUE);
        try {
            Topic<Reading> topic = topic(participant);
            Subscriber subscriber = participant.createSubscriber();
            DataReaderQos readerDefault = DataReaderQosImpl.defaults(participant.getEnvironment())
                    .withPolicy(pf(participant).TimeBasedFilter().withMinimumSeparation(30, TimeUnit.MILLISECONDS));
            subscriber.setDefaultDataReaderQos(readerDefault);

            DataReader<Reading> reader = subscriber.createDataReader(topic);
            DataReaderQos qos = reader.getQos();
            assertEquals(7, qos.getDeadline().getPeriod().getDuration(TimeUnit.SECONDS));
            assertEquals(Durability.Kind.TRANSIENT_LOCAL, qos.getDurability().getKind());
            assertEquals(Reliability.Kind.RELIABLE, qos.get(Reliability.class).getKind());
            // DDS-XTypes 1.3 §7.6.3.1.1: the whole sequence applies to readers
            assertEquals(List.of(XCDR2, XCDR), qos.getRepresentation().getValue());
            assertEquals(30, qos.getTimeBasedFilter().getMinimumSeparation().getDuration(TimeUnit.MILLISECONDS));
            assertEquals(subscriber.copyFromTopicQos(subscriber.getDefaultDataReaderQos(), topic.getQos()), qos);
        } finally {
            participant.close();
        }
    }

    @Test
    void javaomgdds_2_4_with_endpoint_qos_from_topic_a_qos_given_is_taken_as_it_is() throws Exception {
        DomainParticipant participant = participant(Boolean.TRUE);
        try {
            Topic<Reading> topic = topic(participant);
            Publisher publisher = participant.createPublisher();
            Subscriber subscriber = participant.createSubscriber();
            // a default-constructed value included
            DataWriterQos writerValue = DataWriterQosImpl.defaults(participant.getEnvironment());
            assertEquals(writerValue, publisher.createDataWriter(topic, writerValue).getQos());
            assertEquals(writerValue, publisher.createDataWriter(topic, writerValue, null, null).getQos());
            assertTrue(publisher.createDataWriter(topic, writerValue).getQos().getDeadline().getPeriod().isInfinite());

            DataReaderQos readerValue = DataReaderQosImpl.defaults(participant.getEnvironment());
            assertEquals(readerValue, subscriber.createDataReader(topic, readerValue).getQos());
            assertEquals(readerValue, subscriber.createDataReader(topic, readerValue, null, null).getQos());
            assertEquals(Durability.Kind.VOLATILE,
                    subscriber.createDataReader(topic, readerValue).getQos().getDurability().getKind());
        } finally {
            participant.close();
        }
    }

    /**
     * DDS-Java-PSM 1.0 {@code createDataWriter(Topic, DataWriterQos)}: the QoS is "An instance of
     * DataWriterQos or null" (DataReaderQos for {@code createDataReader}); {@code null} is
     * DATA*_QOS_DEFAULT, as the overload without a QoS, in every overload that takes one.
     */
    private static void nullQosIsTheDefault(boolean fromTopic) {
        DomainParticipant participant = participant(fromTopic);
        try {
            Topic<Reading> topic = topic(participant);
            Publisher publisher = participant.createPublisher();
            Subscriber subscriber = participant.createSubscriber();
            publisher.setDefaultDataWriterQos(DataWriterQosImpl.defaults(participant.getEnvironment())
                    .withPolicy(pf(participant).OwnershipStrength().withValue(5)));
            subscriber.setDefaultDataReaderQos(DataReaderQosImpl.defaults(participant.getEnvironment())
                    .withPolicy(pf(participant).TimeBasedFilter().withMinimumSeparation(30, TimeUnit.MILLISECONDS)));
            DataWriterQos writerDefault = publisher.createDataWriter(topic).getQos();
            DataReaderQos readerDefault = subscriber.createDataReader(topic).getQos();
            assertEquals(fromTopic
                    ? publisher.copyFromTopicQos(publisher.getDefaultDataWriterQos(), topic.getQos())
                    : publisher.getDefaultDataWriterQos(), writerDefault);
            assertEquals(fromTopic
                    ? subscriber.copyFromTopicQos(subscriber.getDefaultDataReaderQos(), topic.getQos())
                    : subscriber.getDefaultDataReaderQos(), readerDefault);
            assertEquals(5, writerDefault.getOwnershipStrength().getValue());

            assertEquals(writerDefault, publisher.createDataWriter(topic, null).getQos());
            assertEquals(writerDefault, publisher.createDataWriter(topic, null, null, null).getQos());
            org.zerodds.cdr.TopicTypeSupport<Reading> codec =
                    org.zerodds.cdr.TypeSupportResolver.resolve(Reading.class);
            assertEquals(writerDefault, ((org.zerodds.pub.PublisherImpl) publisher)
                    .createDataWriter(topic, codec, null).getQos());
            assertEquals(readerDefault, subscriber.createDataReader(topic, null).getQos());
            assertEquals(readerDefault, subscriber.createDataReader(topic, null, null, null).getQos());
            assertEquals(readerDefault, ((org.zerodds.sub.SubscriberImpl) subscriber)
                    .createDataReader(topic, codec, null).getQos());
        } finally {
            participant.close();
        }
    }

    @Test
    void javapsm_7_6_2_a_null_qos_is_the_default_of_the_factory_without_the_setting() {
        nullQosIsTheDefault(false);
    }

    @Test
    void javaomgdds_2_4_with_endpoint_qos_from_topic_a_null_qos_is_the_default_with_the_topic_qos() {
        nullQosIsTheDefault(true);
    }

    @Test
    void javaomgdds_2_5_with_endpoint_qos_from_topic_a_reader_of_a_content_filtered_topic_has_the_qos_of_the_related_topic()
            throws Exception {
        DomainParticipant participant = participant(Boolean.TRUE);
        try {
            Topic<Reading> topic = topic(participant);
            ContentFilteredTopic<Reading> filtered = participant.createContentFilteredTopic(
                    "HotReading", topic, "value > 50", List.of());
            Subscriber subscriber = participant.createSubscriber();
            DataReader<Reading> reader = subscriber.createDataReader(filtered);
            assertEquals(subscriber.copyFromTopicQos(subscriber.getDefaultDataReaderQos(), topic.getQos()),
                    reader.getQos());
            assertEquals(7, reader.getQos().getDeadline().getPeriod().getDuration(TimeUnit.SECONDS));
        } finally {
            participant.close();
        }
    }

    @Test
    void javaomgdds_2_5_with_endpoint_qos_from_topic_a_reader_of_a_multi_topic_has_the_subscriber_default()
            throws Exception {
        DomainParticipant participant = participant(Boolean.TRUE);
        try {
            topic(participant);
            MultiTopic<Reading> multiTopic = participant.createMultiTopic("HotReadings", Reading.class,
                    "SELECT * FROM Reading WHERE value > 50", List.of());
            Subscriber subscriber = participant.createSubscriber();
            DataReader<Reading> reader = subscriber.createDataReader(multiTopic);
            // a MultiTopic has no Topic QoS; the default is never combined with one
            assertEquals(subscriber.getDefaultDataReaderQos(), reader.getQos());
            assertTrue(reader.getQos().getDeadline().getPeriod().isInfinite());
        } finally {
            participant.close();
        }
    }

    @Test
    void javaomgdds_2_4_endpoint_qos_from_topic_is_read_from_the_environment_then_the_system_property() {
        ServiceEnvironment none = new ServiceEnvironmentImpl(null);
        Map<String, Object> on = new HashMap<>();
        on.put(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, Boolean.TRUE);
        assertTrue(EndpointQos.fromTopic(new ServiceEnvironmentImpl(on)));
        on.put(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, "1");
        assertTrue(EndpointQos.fromTopic(new ServiceEnvironmentImpl(on)));
        on.put(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, "TRUE");
        assertTrue(EndpointQos.fromTopic(new ServiceEnvironmentImpl(on)));
        on.put(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, "yes");
        assertFalse(EndpointQos.fromTopic(new ServiceEnvironmentImpl(on)));

        String before = System.getProperty(EndpointQos.ENDPOINT_QOS_FROM_TOPIC);
        try {
            System.setProperty(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, "true");
            assertTrue(EndpointQos.fromTopic(none));
            // the participant reads the setting when it is created
            DomainParticipant participant = DomainParticipantFactory.getInstance(none).createParticipant(nextDom());
            System.clearProperty(EndpointQos.ENDPOINT_QOS_FROM_TOPIC);
            try {
                Topic<Reading> topic = topic(participant);
                assertEquals(7, participant.createPublisher().createDataWriter(topic).getQos()
                        .getDeadline().getPeriod().getDuration(TimeUnit.SECONDS));
            } finally {
                participant.close();
            }
            // the map of the environment wins over the system property
            System.setProperty(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, "true");
            Map<String, Object> off = new HashMap<>();
            off.put(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, Boolean.FALSE);
            assertFalse(EndpointQos.fromTopic(new ServiceEnvironmentImpl(off)));
        } finally {
            if (before == null) {
                System.clearProperty(EndpointQos.ENDPOINT_QOS_FROM_TOPIC);
            } else {
                System.setProperty(EndpointQos.ENDPOINT_QOS_FROM_TOPIC, before);
            }
        }
    }

    /**
     * A Topic QoS with every policy a Topic and a DataWriter or DataReader share set to a value
     * other than its default, and TYPE_CONSISTENCY_ENFORCEMENT.
     */
    private static TopicQos everyPolicy() {
        PolicyFactory pf = Qos.pf();
        return Qos.topic()
                .withPolicy(pf.Durability().withTransientLocal())
                .withPolicy(pf.DurabilityService().withHistoryDepth(3))
                .withPolicy(pf.Deadline().withPeriod(7, TimeUnit.SECONDS))
                .withPolicy(pf.LatencyBudget().withDuration(2, TimeUnit.SECONDS))
                .withPolicy(pf.Liveliness().withManualByTopic())
                .withPolicy(pf.Reliability().withReliable())
                .withPolicy(pf.DestinationOrder().withSourceTimestamp())
                .withPolicy(pf.History().withKeepAll())
                .withPolicy(pf.ResourceLimits().withMaxSamples(100))
                .withPolicy(pf.TransportPriority().withValue(9))
                .withPolicy(pf.Lifespan().withDuration(6, TimeUnit.SECONDS))
                .withPolicy(pf.Ownership().withExclusive())
                .withPolicy(pf.Representation().withValue(XCDR2, XCDR))
                .withPolicy(pf.TypeConsistency().withAssignableTypeConsistency());
    }

    @Test
    void javapsm_2_copy_from_topic_qos_gives_a_writer_the_shared_policies_and_the_first_representation() {
        DomainParticipant participant = Qos.factory().createParticipant(nextDom());
        try {
            Publisher publisher = participant.createPublisher();
            DataWriterQos writer = Qos.writer()
                    .withPolicy(Qos.pf().TypeConsistency().withExactNameTypeConsistency())
                    .withPolicy(Qos.pf().OwnershipStrength().withValue(4));
            DataWriterQos merged = publisher.copyFromTopicQos(writer, everyPolicy());
            assertEquals(Durability.Kind.TRANSIENT_LOCAL, merged.getDurability().getKind());
            assertEquals(3, merged.getDurabilityService().getHistoryDepth());
            assertEquals(7, merged.getDeadline().getPeriod().getDuration(TimeUnit.SECONDS));
            assertEquals(2, merged.getLatencyBudget().getDuration().getDuration(TimeUnit.SECONDS));
            assertEquals(Liveliness.Kind.MANUAL_BY_TOPIC, merged.getLiveliness().getKind());
            assertEquals(Reliability.Kind.RELIABLE, merged.getReliability().getKind());
            assertEquals(DestinationOrder.Kind.BY_SOURCE_TIMESTAMP, merged.getDestinationOrder().getKind());
            assertEquals(History.Kind.KEEP_ALL, merged.getHistory().getKind());
            assertEquals(100, merged.getResourceLimits().getMaxSamples());
            assertEquals(9, merged.getTransportPriority().getValue());
            assertEquals(6, merged.getLifespan().getDuration().getDuration(TimeUnit.SECONDS));
            assertEquals(Ownership.Kind.EXCLUSIVE, merged.getOwnership().getKind());
            // DDS-XTypes 1.3 §7.6.3.1.1: "the first element of the sequence applies to writers"
            assertEquals(List.of(XCDR2), merged.getRepresentation().getValue());
            // TYPE_CONSISTENCY_ENFORCEMENT applies to DataReaders (§7.6.3.4); the writer keeps its own
            assertEquals(TypeConsistencyEnforcement.Kind.EXACT_NAME_TYPE_CONSISTENCY,
                    merged.getTypeConsistency().getKind());
            assertEquals(4, merged.getOwnershipStrength().getValue());
        } finally {
            participant.close();
        }
    }

    @Test
    void javapsm_2_copy_from_topic_qos_gives_a_reader_the_shared_policies_and_every_representation() {
        DomainParticipant participant = Qos.factory().createParticipant(nextDom());
        try {
            Subscriber subscriber = participant.createSubscriber();
            DataReaderQos reader = Qos.reader()
                    .withPolicy(Qos.pf().TypeConsistency().withExactNameTypeConsistency())
                    .withPolicy(Qos.pf().TimeBasedFilter().withMinimumSeparation(30, TimeUnit.MILLISECONDS));
            DataReaderQos merged = subscriber.copyFromTopicQos(reader, everyPolicy());
            assertEquals(Durability.Kind.TRANSIENT_LOCAL, merged.getDurability().getKind());
            assertEquals(7, merged.getDeadline().getPeriod().getDuration(TimeUnit.SECONDS));
            assertEquals(2, merged.getLatencyBudget().getDuration().getDuration(TimeUnit.SECONDS));
            assertEquals(Liveliness.Kind.MANUAL_BY_TOPIC, merged.getLiveliness().getKind());
            assertEquals(Reliability.Kind.RELIABLE, merged.get(Reliability.class).getKind());
            assertEquals(DestinationOrder.Kind.BY_SOURCE_TIMESTAMP, merged.getDestinationOrder().getKind());
            assertEquals(History.Kind.KEEP_ALL, merged.getHistory().getKind());
            assertEquals(100, merged.getResourceLimits().getMaxSamples());
            assertEquals(Ownership.Kind.EXCLUSIVE, merged.getOwnership().getKind());
            // "the whole sequence applies to readers of the Topic"
            assertEquals(List.of(XCDR2, XCDR), merged.getRepresentation().getValue());
            assertEquals(TypeConsistencyEnforcement.Kind.EXACT_NAME_TYPE_CONSISTENCY,
                    merged.getTypeConsistency().getKind());
            assertEquals(30, merged.getTimeBasedFilter().getMinimumSeparation().getDuration(TimeUnit.MILLISECONDS));
        } finally {
            participant.close();
        }
    }

    @Test
    void xtypes_7_6_3_1_1_an_empty_representation_list_of_the_topic_is_xcdr_for_writer_and_reader() {
        DomainParticipant participant = Qos.factory().createParticipant(nextDom());
        try {
            TopicQos empty = Qos.topic().withPolicy(Qos.pf().Representation().withValue(new short[0]));
            DataWriterQos writer = participant.createPublisher().copyFromTopicQos(
                    Qos.writer().withPolicy(Qos.pf().Representation().withValue(XCDR2)), empty);
            assertEquals(List.of(XCDR), writer.getRepresentation().getValue());
            DataReaderQos reader = participant.createSubscriber().copyFromTopicQos(
                    Qos.reader().withPolicy(Qos.pf().Representation().withValue(XCDR2)), empty);
            assertEquals(List.of(XCDR), reader.getRepresentation().getValue());
        } finally {
            participant.close();
        }
    }
}
