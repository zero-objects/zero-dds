// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// zerodds/psm/endpoint_qos.hpp — DATAWRITER_QOS_DEFAULT, DATAWRITER_QOS_USE_TOPIC_QOS,
// DATAREADER_QOS_DEFAULT and DATAREADER_QOS_USE_TOPIC_QOS (DDS 1.4 §2.2.2.4.1.5,
// §2.2.2.5.2.5) for the constructors of `dds::pub::DataWriter` and `dds::sub::DataReader`.
//
// DDS-PSM-Cxx 1.0 has no such constants. A DataWriter is created without a QoS (the
// Publisher's default) or with a QoS value, and the Topic QoS is combined into a value by
// the application (§7.13.1 `pub::qos::DataWriterQos dwqos(tqos);`, or
// `dwqos = pub.default_writer_qos(); dwqos = topic.qos();`). A placeholder passes the
// choice on to the C API, which resolves it at the call with the rule of every ZeroDDS
// binding (`zerodds_datawriter_qos_use_topic_qos()` and the three others of zerodds.h):
//
//   dds::pub::DataWriter<T> dw(pub, topic, zerodds::psm::DATAWRITER_QOS_USE_TOPIC_QOS);
//   dds::sub::DataReader<T> dr(sub, topic, zerodds::psm::DATAREADER_QOS_DEFAULT, &listener);
//
// - DATAWRITER_QOS_DEFAULT / DATAREADER_QOS_DEFAULT: what the constructor without a QoS does,
//   for the constructors that also take a listener: the default QoS the Publisher or
//   Subscriber holds at the call; with the runtime setting `dcps.endpoint_qos_from_topic`
//   that default with the Topic QoS copied over it.
// - DATAWRITER_QOS_USE_TOPIC_QOS / DATAREADER_QOS_USE_TOPIC_QOS: that default with the Topic
//   QoS copied over it (`copy_from_topic_qos`, DDS 1.4 §2.2.2.4.1.17, §2.2.2.5.2.17); for a
//   reader of a ContentFilteredTopic the related Topic's QoS. A MultiTopic has no Topic QoS:
//   a DataReader on one refuses DATAREADER_QOS_USE_TOPIC_QOS with
//   `dds::core::InvalidArgumentError`.
//
// The placeholders are no QoS values: they are no `DataWriterQos` and cannot be copied into
// one.

#ifndef ZERODDS_PSM_ENDPOINT_QOS_HPP
#define ZERODDS_PSM_ENDPOINT_QOS_HPP

#include "zerodds.h"

namespace zerodds {
namespace psm {

/// A placeholder for the QoS argument of a DataWriter's creation (DDS 1.4 §2.2.2.4.1.5).
struct DataWriterQosPlaceholder {
    /// 0: DATAWRITER_QOS_DEFAULT, 1: DATAWRITER_QOS_USE_TOPIC_QOS.
    int use_topic_qos;

    /// The address the C API takes for the placeholder.
    const zerodds_ZeroDdsDataWriterQos* native() const {
        return use_topic_qos != 0 ? zerodds_datawriter_qos_use_topic_qos()
                                  : zerodds_datawriter_qos_default();
    }
};

/// A placeholder for the QoS argument of a DataReader's creation (DDS 1.4 §2.2.2.5.2.5).
struct DataReaderQosPlaceholder {
    /// 0: DATAREADER_QOS_DEFAULT, 1: DATAREADER_QOS_USE_TOPIC_QOS.
    int use_topic_qos;

    /// The address the C API takes for the placeholder.
    const zerodds_ZeroDdsDataReaderQos* native() const {
        return use_topic_qos != 0 ? zerodds_datareader_qos_use_topic_qos()
                                  : zerodds_datareader_qos_default();
    }
};

// Aggregates with constant initialisers: initialised before any dynamic initialisation, so a
// static object of the application may use them.
static const DataWriterQosPlaceholder DATAWRITER_QOS_DEFAULT = {0};
static const DataWriterQosPlaceholder DATAWRITER_QOS_USE_TOPIC_QOS = {1};
static const DataReaderQosPlaceholder DATAREADER_QOS_DEFAULT = {0};
static const DataReaderQosPlaceholder DATAREADER_QOS_USE_TOPIC_QOS = {1};

} // namespace psm
} // namespace zerodds

#endif // ZERODDS_PSM_ENDPOINT_QOS_HPP
