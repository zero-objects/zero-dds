// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// dds/sub/qos/DataReaderQos.hpp — DataReaderQos (DDS-PSM-Cxx 1.0 §7.6).
// PARTITION, PRESENTATION and GROUP_DATA belong to the Subscriber, TOPIC_DATA
// to the Topic (DDS 1.4 §2.2.3).

#ifndef ZERODDS_DDS_SUB_QOS_DATAREADERQOS_HPP
#define ZERODDS_DDS_SUB_QOS_DATAREADERQOS_HPP


#include "zerodds/psm/cxx.hpp"
#include "dds/core/TEntityQos.hpp"
#include "dds/core/policy/CorePolicy.hpp"
#include "dds/topic/qos/TopicQos.hpp"

namespace dds {
namespace sub {
namespace qos {

namespace detail {
namespace p = ::dds::core::policy;
typedef ::dds::core::detail::PolicySet<
    p::UserData, p::Durability, p::Deadline, p::LatencyBudget, p::Liveliness, p::Reliability,
    p::DestinationOrder, p::History, p::ResourceLimits, p::Ownership, p::TimeBasedFilter,
    p::ReaderDataLifecycle, p::DataRepresentation, p::TypeConsistencyEnforcement>
    DataReaderQosPolicies;
} // namespace detail

class DataReaderQos : public ::dds::core::TEntityQos<detail::DataReaderQosPolicies> {
public:
    typedef ::dds::core::TEntityQos<detail::DataReaderQosPolicies> BASE_T;

    DataReaderQos() {}
#if ZERODDS_CXX11
    DataReaderQos(const DataReaderQos&) = default;
    DataReaderQos(DataReaderQos&&) = default;
    DataReaderQos& operator=(const DataReaderQos&) = default;
    DataReaderQos& operator=(DataReaderQos&&) = default;
#endif
    /// Takes the policies of another QoS kind, the Topic's among them.
    template <typename D>
    DataReaderQos(const ::dds::core::TEntityQos<D>& qos) : BASE_T(qos) {}
    /// The Topic QoS over the DataReader's defaults, as `copy_from_topic_qos` (DDS 1.4
    /// §2.2.2.5.2.17) and DATAREADER_QOS_USE_TOPIC_QOS take it: the policies a Topic and a
    /// DataReader both carry, DATA_REPRESENTATION the Topic's whole list, an empty list being
    /// XCDR (DDS-XTypes 1.3 §7.6.3.1.1).
    DataReaderQos(const ::dds::topic::qos::TopicQos& tqos) : BASE_T(tqos) { empty_list_is_xcdr(); }
    using BASE_T::operator=;
    /// `drqos = topic.qos()`: the Topic QoS over this QoS, as the constructor from a TopicQos.
    DataReaderQos& operator=(const ::dds::topic::qos::TopicQos& tqos) {
        BASE_T::operator=(tqos);
        empty_list_is_xcdr();
        return *this;
    }

private:
    /// The rule of zerodds_sub_copy_from_topic_qos (zerodds-dcps `copy_topic_qos_to_reader`)
    /// for DATA_REPRESENTATION: an empty list given is the single element XCDR.
    void empty_list_is_xcdr() {
        namespace p = ::dds::core::policy;
        const p::DataRepresentation& list = policy<p::DataRepresentation>();
        if (list.is_set() && list.value().empty()) {
            policy(p::DataRepresentation(p::DataRepresentationIdSeq(1, p::DataRepresentationId(0))));
        }
    }
};

} // namespace qos
} // namespace sub
} // namespace dds

#endif // ZERODDS_DDS_SUB_QOS_DATAREADERQOS_HPP
