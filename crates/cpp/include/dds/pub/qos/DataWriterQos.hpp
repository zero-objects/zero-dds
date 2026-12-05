// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// dds/pub/qos/DataWriterQos.hpp — DataWriterQos (DDS-PSM-Cxx 1.0 §7.6).
// PARTITION, PRESENTATION and GROUP_DATA belong to the Publisher, TOPIC_DATA
// to the Topic (DDS 1.4 §2.2.3).

#ifndef ZERODDS_DDS_PUB_QOS_DATAWRITERQOS_HPP
#define ZERODDS_DDS_PUB_QOS_DATAWRITERQOS_HPP


#include "zerodds/psm/cxx.hpp"
#include "dds/core/TEntityQos.hpp"
#include "dds/core/policy/CorePolicy.hpp"
#include "dds/topic/qos/TopicQos.hpp"

namespace dds {
namespace pub {
namespace qos {

namespace detail {
namespace p = ::dds::core::policy;
typedef ::dds::core::detail::PolicySet<
    p::UserData, p::Durability, p::DurabilityService, p::Deadline, p::LatencyBudget,
    p::Liveliness, p::Reliability, p::DestinationOrder, p::History, p::ResourceLimits,
    p::TransportPriority, p::Lifespan, p::Ownership, p::OwnershipStrength,
    p::WriterDataLifecycle, p::DataRepresentation>
    DataWriterQosPolicies;
} // namespace detail

class DataWriterQos : public ::dds::core::TEntityQos<detail::DataWriterQosPolicies> {
public:
    typedef ::dds::core::TEntityQos<detail::DataWriterQosPolicies> BASE_T;

    /// DDS 1.4 §2.2.3: the default RELIABILITY of a DataWriter is RELIABLE.
    DataWriterQos() { init_reliability(); }
#if ZERODDS_CXX11
    DataWriterQos(const DataWriterQos&) = default;
    DataWriterQos(DataWriterQos&&) = default;
    DataWriterQos& operator=(const DataWriterQos&) = default;
    DataWriterQos& operator=(DataWriterQos&&) = default;
#endif
    /// Takes the policies of another QoS kind, the Topic's among them
    /// (`DataWriterQos dwqos(tqos)`); the DataWriter's RELIABLE default stays
    /// where the other QoS has no RELIABILITY.
    template <typename D>
    DataWriterQos(const ::dds::core::TEntityQos<D>& qos) : BASE_T() {
        init_reliability();
        BASE_T::operator=(qos);
    }
    /// DDS-PSM-Cxx 1.0 §7.13.1 `DataWriterQos dwqos(tqos)`: the Topic QoS over the DataWriter's
    /// defaults, as `copy_from_topic_qos` (DDS 1.4 §2.2.2.4.1.17) and DATAWRITER_QOS_USE_TOPIC_QOS
    /// take it: the policies a Topic and a DataWriter both carry, of DATA_REPRESENTATION the
    /// first element of the Topic's list, an empty list being XCDR (DDS-XTypes 1.3 §7.6.3.1.1).
    DataWriterQos(const ::dds::topic::qos::TopicQos& tqos) : BASE_T() {
        init_reliability();
        take_topic_qos(tqos);
    }
    using BASE_T::operator=;
    /// `dwqos = topic.qos()`: the Topic QoS over this QoS, as the constructor from a TopicQos.
    DataWriterQos& operator=(const ::dds::topic::qos::TopicQos& tqos) {
        take_topic_qos(tqos);
        return *this;
    }

private:
    /// The policies both carry, copied as they are, then DATA_REPRESENTATION as a writer
    /// takes it from a Topic. The rule is the one of zerodds_pub_copy_from_topic_qos
    /// (zerodds-dcps `copy_topic_qos_to_writer`); the policy sets of the two QoS kinds make the
    /// list of policies.
    void take_topic_qos(const ::dds::topic::qos::TopicQos& tqos) {
        namespace p = ::dds::core::policy;
        BASE_T::operator=(tqos);
        const p::DataRepresentation& topic_list = tqos.policy<p::DataRepresentation>();
        if (topic_list.is_set()) {
            const p::DataRepresentationId first =
                topic_list.value().empty() ? p::DataRepresentationId(0) : topic_list.value()[0];
            policy(p::DataRepresentation(p::DataRepresentationIdSeq(1, first)));
        }
    }

    void init_reliability() {
        policy(::dds::core::policy::Reliability(::dds::core::policy::ReliabilityKind::RELIABLE,
                                                ::dds::core::Duration::from_millisecs(100)));
    }
};

} // namespace qos
} // namespace pub
} // namespace dds

#endif // ZERODDS_DDS_PUB_QOS_DATAWRITERQOS_HPP
