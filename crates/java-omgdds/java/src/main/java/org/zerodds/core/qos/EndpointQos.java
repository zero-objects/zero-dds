// SPDX-License-Identifier: Apache-2.0
package org.zerodds.core.qos;

import org.omg.dds.core.ServiceEnvironment;
import org.omg.dds.core.policy.DataRepresentation;
import org.omg.dds.core.policy.QosPolicy;
import org.omg.dds.core.policy.TypeConsistencyEnforcement;
import org.omg.dds.pub.DataWriterQos;
import org.omg.dds.sub.DataReaderQos;
import org.omg.dds.topic.TopicQos;
import org.zerodds.ServiceEnvironmentImpl;

import java.util.Collections;
import java.util.List;
import java.util.Map;

/**
 * The QoS a DataWriter or DataReader is created with when the application gives none, and
 * {@code copy_from_topic_qos} (DDS 1.4 §2.2.2.4.1.5, §2.2.2.4.1.17, §2.2.2.5.2.5,
 * §2.2.2.5.2.17), by the rule of the Rust runtime ({@code EndpointQosArg::resolve} and
 * {@code copy_topic_qos_to_writer} / {@code copy_topic_qos_to_reader} in
 * {@code crates/dcps/src/qos.rs}), so that the three arguments of the PIM mean the same in
 * every binding of ZeroDDS:
 *
 * <ul>
 *   <li>a QoS given is taken as it is;</li>
 *   <li>no QoS given ({@code createDataWriter(Topic)}, or {@code null} for the QoS, "An instance of
 *       DataWriterQos or null"; the PIM's {@code DATAWRITER_QOS_DEFAULT})
 *       is the default the Publisher or Subscriber holds at the call; with the setting
 *       {@code dcps.endpoint_qos_from_topic} that default with the Topic QoS copied over it;</li>
 *   <li>{@code DATAWRITER_QOS_USE_TOPIC_QOS}, which DDS-Java-PSM 1.0 has no constant for, is
 *       {@code createDataWriter(topic, publisher.copyFromTopicQos(publisher.getDefaultDataWriterQos(),
 *       topic.getQos()))}, the pattern the PSM documents at {@code Publisher.createDataWriter}.</li>
 * </ul>
 */
public final class EndpointQos {

    private EndpointQos() {}

    /**
     * The setting {@code dcps.endpoint_qos_from_topic} under its Java name: the key in the map
     * of {@link ServiceEnvironmentImpl#ServiceEnvironmentImpl(Map)} and the system property.
     */
    public static final String ENDPOINT_QOS_FROM_TOPIC = "zerodds.dcps.endpoint_qos_from_topic";

    /** The environment variable of {@code dcps.endpoint_qos_from_topic} the Rust runtime reads. */
    public static final String ENDPOINT_QOS_FROM_TOPIC_ENV = "ZERODDS_ENDPOINT_QOS_FROM_TOPIC";

    /**
     * The setting {@code dcps.endpoint_qos_from_topic} for the participants of
     * {@code environment}: the entry {@value #ENDPOINT_QOS_FROM_TOPIC} of the map the environment
     * was created with, else the system property of that name, else the environment variable
     * {@value #ENDPOINT_QOS_FROM_TOPIC_ENV}, else {@code false}. A {@code Boolean} is taken as it
     * is; a text is on when it is {@code 1} or {@code true} in any case, as the Rust runtime reads
     * the variable, and off otherwise.
     */
    public static boolean fromTopic(ServiceEnvironment environment) {
        Object value = null;
        if (environment instanceof ServiceEnvironmentImpl) {
            value = ((ServiceEnvironmentImpl) environment).environmentProperty(ENDPOINT_QOS_FROM_TOPIC);
        }
        if (value == null) {
            value = System.getProperty(ENDPOINT_QOS_FROM_TOPIC);
        }
        if (value == null) {
            value = System.getenv(ENDPOINT_QOS_FROM_TOPIC_ENV);
        }
        return flag(value);
    }

    static boolean flag(Object value) {
        if (value instanceof Boolean) {
            return (Boolean) value;
        }
        if (value == null) {
            return false;
        }
        String text = value.toString().trim();
        return text.equals("1") || text.equalsIgnoreCase("true");
    }

    /**
     * The QoS of a DataWriter created without one (DDS 1.4 §2.2.2.4.1.5): {@code defaults}, the
     * Publisher's default; with {@code fromTopic} that default with {@code topic} copied over it
     * ({@link #copyTopicQos(DataWriterQos, TopicQos)}).
     */
    public static DataWriterQos writerDefault(DataWriterQos defaults, TopicQos topic, boolean fromTopic) {
        return fromTopic ? copyTopicQos(defaults, topic) : defaults;
    }

    /**
     * The QoS of a DataReader created without one (DDS 1.4 §2.2.2.5.2.5), as
     * {@link #writerDefault}: {@code topic} is the Topic QoS of the Topic, of a
     * ContentFilteredTopic its related Topic's, and {@code null} for a MultiTopic, which has no
     * Topic QoS; the reader then has the Subscriber's default.
     */
    public static DataReaderQos readerDefault(DataReaderQos defaults, TopicQos topic, boolean fromTopic) {
        return fromTopic && topic != null ? copyTopicQos(defaults, topic) : defaults;
    }

    /**
     * {@code copy_from_topic_qos} for a DataWriter (DDS 1.4 §2.2.2.4.1.17): the policies a Topic
     * and a DataWriter both carry, taken from the Topic. Those are DURABILITY,
     * DURABILITY_SERVICE, DEADLINE, LATENCY_BUDGET, LIVELINESS, RELIABILITY, DESTINATION_ORDER,
     * HISTORY, RESOURCE_LIMITS, TRANSPORT_PRIORITY, LIFESPAN, OWNERSHIP and DATA_REPRESENTATION,
     * of which "the first element of the sequence applies to writers of the Topic"
     * (DDS-XTypes 1.3 §7.6.3.1.1; an empty list is the single element XCDR). TOPIC_DATA is the
     * Topic's alone. TYPE_CONSISTENCY_ENFORCEMENT "applies to DataReaders" (§7.6.3.4) and is not
     * a member of the TopicQos of DDS-XTypes 1.3 Annex D; DDS-Java-PSM 1.0 marks it as a policy of
     * all three, and it is not copied. The QoS given is not changed.
     */
    public static DataWriterQos copyTopicQos(DataWriterQos writer, TopicQos topic) {
        DataWriterQos merged = writer;
        for (Map.Entry<Class<? extends QosPolicy>, ? extends QosPolicy> entry
                : QosCompatibility.wide(topic).entrySet()) {
            QosPolicy policy = entry.getValue();
            if (!(policy instanceof QosPolicy.ForDataWriter) || policy instanceof TypeConsistencyEnforcement) {
                continue;
            }
            if (policy instanceof DataRepresentation) {
                DataRepresentation representation = (DataRepresentation) policy;
                policy = representation.withValue(Collections.singletonList(
                        effective(representation.getValue()).get(0)));
            }
            merged = merged.withPolicy((QosPolicy.ForDataWriter) policy);
        }
        return merged;
    }

    /**
     * {@code copy_from_topic_qos} for a DataReader (DDS 1.4 §2.2.2.5.2.17): DURABILITY,
     * DEADLINE, LATENCY_BUDGET, LIVELINESS, RELIABILITY, DESTINATION_ORDER, HISTORY,
     * RESOURCE_LIMITS, OWNERSHIP and DATA_REPRESENTATION, whose whole sequence "applies to readers
     * of the Topic" (DDS-XTypes 1.3 §7.6.3.1.1; an empty list is the single element XCDR).
     * TYPE_CONSISTENCY_ENFORCEMENT is not copied, as for a writer. The QoS given is not changed.
     */
    public static DataReaderQos copyTopicQos(DataReaderQos reader, TopicQos topic) {
        DataReaderQos merged = reader;
        for (Map.Entry<Class<? extends QosPolicy>, ? extends QosPolicy> entry
                : QosCompatibility.wide(topic).entrySet()) {
            QosPolicy policy = entry.getValue();
            if (!(policy instanceof QosPolicy.ForDataReader) || policy instanceof TypeConsistencyEnforcement) {
                continue;
            }
            if (policy instanceof DataRepresentation) {
                DataRepresentation representation = (DataRepresentation) policy;
                policy = representation.withValue(effective(representation.getValue()));
            }
            merged = merged.withPolicy((QosPolicy.ForDataReader) policy);
        }
        return merged;
    }

    /** DDS-XTypes 1.3 §7.6.3.1.1: an empty list of representations is the single element XCDR. */
    private static List<Short> effective(List<Short> representations) {
        if (representations == null || representations.isEmpty()) {
            return Collections.singletonList(DataRepresentation.Id.XCDR_DATA_REPRESENTATION);
        }
        return representations;
    }
}
