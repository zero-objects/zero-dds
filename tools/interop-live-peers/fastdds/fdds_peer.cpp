// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// A Fast DDS 3.x peer for the types of live.idl, for the live measurements of
// tools/interop-live-peers (README.md there). Built by ../fastdds.sh.
//
//   fdds_peer pub|sub <type> -d <domain> [-x 1|2] [--value V] [--secs S]
//   fdds_peer discover -d <domain> [-x 1|2] [--secs S]
//
// <type>: a1, a2, float128, char8, byte (Test::struct_a1, ...), topic "test".
// discover: registers no type. It waits for a writer on "test", takes the
// TypeObject the TypeLookup service resolved from the registry, builds a
// DynamicType from it, creates a reader with that type and prints the samples.
// Prints MATCHED, INCONSISTENT_TOPIC, INCOMPATIBLE_QOS, WRITE, RECV,
// DISCOVERED_WRITER, REGISTRY lines.

#include "livePubSubTypes.hpp"

// The version of the Fast DDS CMake package the peer was built against
// (CMakeLists.txt), printed in the first line.
#ifndef FDDS_PEER_FASTDDS_VERSION
#define FDDS_PEER_FASTDDS_VERSION "unknown"
#endif

#include <fastdds/dds/builtin/topic/PublicationBuiltinTopicData.hpp>
#include <fastdds/dds/domain/DomainParticipant.hpp>
#include <fastdds/dds/domain/DomainParticipantFactory.hpp>
#include <fastdds/dds/domain/DomainParticipantListener.hpp>
#include <fastdds/dds/publisher/DataWriter.hpp>
#include <fastdds/dds/publisher/Publisher.hpp>
#include <fastdds/dds/publisher/qos/DataWriterQos.hpp>
#include <fastdds/dds/subscriber/DataReader.hpp>
#include <fastdds/dds/subscriber/SampleInfo.hpp>
#include <fastdds/dds/subscriber/Subscriber.hpp>
#include <fastdds/dds/subscriber/qos/DataReaderQos.hpp>
#include <fastdds/dds/topic/Topic.hpp>
#include <fastdds/dds/topic/TypeSupport.hpp>
#include <fastdds/dds/xtypes/dynamic_types/DynamicData.hpp>
#include <fastdds/dds/xtypes/dynamic_types/DynamicDataFactory.hpp>
#include <fastdds/dds/xtypes/dynamic_types/DynamicPubSubType.hpp>
#include <fastdds/dds/xtypes/dynamic_types/DynamicType.hpp>
#include <fastdds/dds/xtypes/dynamic_types/DynamicTypeBuilder.hpp>
#include <fastdds/dds/xtypes/dynamic_types/DynamicTypeBuilderFactory.hpp>
#include <fastdds/dds/xtypes/type_representation/ITypeObjectRegistry.hpp>
#include <fastdds/dds/xtypes/type_representation/TypeObject.hpp>
#include <fastdds/dds/xtypes/utils.hpp>

#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <mutex>
#include <sstream>
#include <string>
#include <thread>

using namespace eprosima::fastdds::dds;

namespace {

struct Opts {
  std::string mode;
  std::string type;
  int domain = 0;
  int xcdr = 2;
  std::string value = "1";
  int secs = 15;
};

std::string hex16(const void* p)
{
  const unsigned char* b = static_cast<const unsigned char*>(p);
  char out[64];
  for (int i = 0; i < 16; ++i) {
    std::snprintf(out + 2 * i, 3, "%02x", b[i]);
  }
  return std::string(out, 32);
}

void fill(Test::struct_a1& s, const std::string& v) { s.x1(std::atoi(v.c_str())); }
void fill(Test::struct_a2& s, const std::string& v)
{
  s.x1(std::atoi(v.c_str()));
  const std::string::size_type c = v.find(',');
  s.x2(c == std::string::npos ? 0 : std::atoi(v.c_str() + c + 1));
}
void fill(Test::struct_primitive_float128& s, const std::string& v)
{
  std::memset(&s.x1(), 0, sizeof(long double));
  s.x1(std::strtold(v.c_str(), nullptr));
}
void fill(Test::struct_primitive_char8& s, const std::string& v) { s.x1(v.empty() ? 0 : v[0]); }
void fill(Test::struct_primitive_byte& s, const std::string& v)
{
  s.x1(static_cast<uint8_t>(std::atoi(v.c_str())));
}

std::string show(const Test::struct_a1& s) { return "x1=" + std::to_string(s.x1()); }
std::string show(const Test::struct_a2& s)
{
  return "x1=" + std::to_string(s.x1()) + " x2=" + std::to_string(s.x2());
}
std::string show(const Test::struct_primitive_float128& s)
{
  char buf[96];
  std::snprintf(buf, sizeof buf, "x1=%.21Lg", s.x1());
  // The member as Fast CDR left it (16 octets copied from the wire).
  return std::string(buf) + " octets(memory)=" +
         hex16(&const_cast<Test::struct_primitive_float128&>(s).x1());
}
std::string show(const Test::struct_primitive_char8& s)
{
  return "x1=" + std::to_string(static_cast<int>(static_cast<unsigned char>(s.x1())));
}
std::string show(const Test::struct_primitive_byte& s) { return "x1=" + std::to_string(static_cast<int>(s.x1())); }

DataRepresentationId_t representation(const Opts& o)
{
  return o.xcdr == 1 ? XCDR_DATA_REPRESENTATION : XCDR2_DATA_REPRESENTATION;
}

void check_topic(Topic* topic, int32_t& last)
{
  InconsistentTopicStatus its;
  if (topic->get_inconsistent_topic_status(its) == RETCODE_OK && its.total_count != last) {
    last = its.total_count;
    std::printf("INCONSISTENT_TOPIC total_count=%d\n", its.total_count);
  }
}

DataReaderQos reader_qos(const Opts& o)
{
  DataReaderQos qos = DATAREADER_QOS_DEFAULT;
  qos.reliability().kind = RELIABLE_RELIABILITY_QOS;
  qos.representation().m_value.clear();
  qos.representation().m_value.push_back(representation(o));
  return qos;
}

template <typename PST, typename T>
int run(DomainParticipant* dp, const Opts& o)
{
  TypeSupport ts(new PST());
  if (ts.register_type(dp) != RETCODE_OK) {
    std::printf("ERROR register_type\n");
    return 1;
  }
  Topic* topic = dp->create_topic("test", ts.get_type_name(), TOPIC_QOS_DEFAULT);
  if (topic == nullptr) {
    std::printf("ERROR create_topic\n");
    return 1;
  }
  std::printf("TYPE %s TOPIC test\n", ts.get_type_name().c_str());
  int32_t last_its = 0;
  const auto end = std::chrono::steady_clock::now() + std::chrono::seconds(o.secs);
  if (o.mode == "pub") {
    Publisher* pub = dp->create_publisher(PUBLISHER_QOS_DEFAULT);
    DataWriterQos qos = DATAWRITER_QOS_DEFAULT;
    qos.reliability().kind = RELIABLE_RELIABILITY_QOS;
    qos.representation().m_value.clear();
    qos.representation().m_value.push_back(representation(o));
    DataWriter* w = pub->create_datawriter(topic, qos);
    if (w == nullptr) {
      std::printf("ERROR create_datawriter\n");
      return 1;
    }
    T sample;
    fill(sample, o.value);
    std::printf("SAMPLE %s\n", show(sample).c_str());
    int32_t last_match = 0, last_iq = 0;
    int written = 0, tick = 0;
    while (std::chrono::steady_clock::now() < end) {
      PublicationMatchedStatus pm;
      if (w->get_publication_matched_status(pm) == RETCODE_OK && pm.total_count != last_match) {
        last_match = pm.total_count;
        std::printf("MATCHED current_count=%d total_count=%d\n", pm.current_count, pm.total_count);
      }
      OfferedIncompatibleQosStatus iq;
      if (w->get_offered_incompatible_qos_status(iq) == RETCODE_OK && iq.total_count != last_iq) {
        last_iq = iq.total_count;
        std::printf("INCOMPATIBLE_QOS last_policy_id=%u\n", iq.last_policy_id);
      }
      check_topic(topic, last_its);
      if (pm.current_count > 0 && ++tick % 5 == 0) {
        if (w->write(&sample) == RETCODE_OK) {
          std::printf("WRITE %d\n", ++written);
        }
      }
      std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }
  } else {
    Subscriber* sub = dp->create_subscriber(SUBSCRIBER_QOS_DEFAULT);
    DataReader* r = sub->create_datareader(topic, reader_qos(o));
    if (r == nullptr) {
      std::printf("ERROR create_datareader\n");
      return 1;
    }
    int32_t last_match = 0, last_iq = 0;
    int received = 0;
    while (std::chrono::steady_clock::now() < end) {
      SubscriptionMatchedStatus sm;
      if (r->get_subscription_matched_status(sm) == RETCODE_OK && sm.total_count != last_match) {
        last_match = sm.total_count;
        std::printf("MATCHED current_count=%d total_count=%d\n", sm.current_count, sm.total_count);
      }
      RequestedIncompatibleQosStatus iq;
      if (r->get_requested_incompatible_qos_status(iq) == RETCODE_OK && iq.total_count != last_iq) {
        last_iq = iq.total_count;
        std::printf("INCOMPATIBLE_QOS last_policy_id=%u\n", iq.last_policy_id);
      }
      check_topic(topic, last_its);
      T s;
      SampleInfo info;
      while (r->take_next_sample(&s, &info) == RETCODE_OK) {
        if (info.valid_data) {
          std::printf("RECV %d %s\n", ++received, show(s).c_str());
        }
      }
      std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }
    std::printf("RECEIVED %d\n", received);
  }
  return 0;
}

class ProbeListener : public DomainParticipantListener {
public:
  void on_data_writer_discovery(DomainParticipant*, eprosima::fastdds::rtps::WriterDiscoveryStatus reason,
                                const PublicationBuiltinTopicData& info, bool& should_be_ignored) override
  {
    should_be_ignored = false;
    if (reason != eprosima::fastdds::rtps::WriterDiscoveryStatus::DISCOVERED_WRITER ||
        info.topic_name.to_string() != "test") {
      return;
    }
    std::lock_guard<std::mutex> lock(mutex);
    type_name = info.type_name.to_string();
    type_information = info.type_information.type_information;
    assigned = info.type_information.assigned();
    std::printf("DISCOVERED_WRITER topic=test type=%s type_information=%d\n", type_name.c_str(),
                assigned ? 1 : 0);
    discovered = true;
  }

  std::mutex mutex;
  std::atomic<bool> discovered{false};
  std::string type_name;
  xtypes::TypeInformation type_information;
  bool assigned = false;
};

int discover(DomainParticipant* dp, ProbeListener& listener, const Opts& o)
{
  const auto end = std::chrono::steady_clock::now() + std::chrono::seconds(o.secs);
  DynamicType::_ref_type dyn;
  DataReader* r = nullptr;
  Topic* topic = nullptr;
  int32_t last_match = 0, last_its = 0;
  int received = 0, tries = 0;
  while (std::chrono::steady_clock::now() < end) {
    if (!dyn && listener.discovered.load() && tries < 50) {
      ++tries;
      std::string name;
      xtypes::TypeInformation ti;
      {
        std::lock_guard<std::mutex> lock(listener.mutex);
        name = listener.type_name;
        ti = listener.type_information;
      }
      xtypes::ITypeObjectRegistry& reg = DomainParticipantFactory::get_instance()->type_object_registry();
      xtypes::TypeObject obj;
      ReturnCode_t rc = reg.get_type_object(ti.complete().typeid_with_size().type_id(), obj);
      const char* which = "complete";
      if (rc != RETCODE_OK) {
        rc = reg.get_type_object(ti.minimal().typeid_with_size().type_id(), obj);
        which = "minimal";
      }
      if (tries == 1 || rc == RETCODE_OK) {
        std::printf("REGISTRY try=%d %s rc=%d\n", tries, which, static_cast<int>(rc));
      }
      if (rc == RETCODE_OK) {
        auto builder = DynamicTypeBuilderFactory::get_instance()->create_type_w_type_object(obj);
        if (!builder) {
          std::printf("ERROR create_type_w_type_object\n");
          return 1;
        }
        dyn = builder->build();
        TypeSupport ts(new DynamicPubSubType(dyn));
        if (ts.register_type(dp, name) != RETCODE_OK) {
          std::printf("ERROR register_type %s\n", name.c_str());
          return 1;
        }
        topic = dp->create_topic("test", name, TOPIC_QOS_DEFAULT);
        Subscriber* sub = dp->create_subscriber(SUBSCRIBER_QOS_DEFAULT);
        r = sub->create_datareader(topic, reader_qos(o));
        std::printf("READER type=%s created=%d\n", name.c_str(), r != nullptr ? 1 : 0);
      }
    }
    if (r != nullptr) {
      SubscriptionMatchedStatus sm;
      if (r->get_subscription_matched_status(sm) == RETCODE_OK && sm.total_count != last_match) {
        last_match = sm.total_count;
        std::printf("MATCHED current_count=%d total_count=%d\n", sm.current_count, sm.total_count);
      }
      check_topic(topic, last_its);
      DynamicData::_ref_type data = DynamicDataFactory::get_instance()->create_data(dyn);
      SampleInfo info;
      while (r->take_next_sample(&data, &info) == RETCODE_OK) {
        if (info.valid_data) {
          std::stringstream ss;
          json_serialize(data, DynamicDataJsonFormat::EPROSIMA, ss);
          std::string text = ss.str();
          for (char& c : text) {
            if (c == '\n') c = ' ';
          }
          std::printf("RECV %d %s\n", ++received, text.c_str());
        }
      }
    }
    std::this_thread::sleep_for(std::chrono::milliseconds(100));
  }
  std::printf("RECEIVED %d\n", received);
  return 0;
}

}  // namespace

int main(int argc, char** argv)
{
  std::setvbuf(stdout, nullptr, _IOLBF, 0);
  Opts o;
  if (argc < 2) {
    std::printf("usage: fdds_peer pub|sub <type> | discover  -d <domain> [-x 1|2] [--value V] [--secs S]\n");
    return 2;
  }
  o.mode = argv[1];
  int i = 2;
  if (o.mode != "discover") {
    if (argc < 3) return 2;
    o.type = argv[2];
    i = 3;
  }
  for (; i < argc; ++i) {
    const std::string a = argv[i];
    const bool more = i + 1 < argc;
    if (a == "-d" && more) o.domain = std::atoi(argv[++i]);
    else if (a == "-x" && more) o.xcdr = std::atoi(argv[++i]);
    else if (a == "--value" && more) o.value = argv[++i];
    else if (a == "--secs" && more) o.secs = std::atoi(argv[++i]);
    else {
      std::printf("unknown argument %s\n", a.c_str());
      return 2;
    }
  }
  std::printf("FastDDS %s %s type=%s domain=%d xcdr=%d\n", FDDS_PEER_FASTDDS_VERSION, o.mode.c_str(),
              o.type.c_str(), o.domain, o.xcdr);
  ProbeListener listener;
  StatusMask mask = StatusMask::none();
  DomainParticipant* dp = DomainParticipantFactory::get_instance()->create_participant(
    o.domain, PARTICIPANT_QOS_DEFAULT, o.mode == "discover" ? &listener : nullptr, mask);
  if (dp == nullptr) {
    std::printf("ERROR create_participant\n");
    return 1;
  }
  int rc = 2;
  if (o.mode == "discover") rc = discover(dp, listener, o);
  else if (o.type == "a1") rc = run<Test::struct_a1PubSubType, Test::struct_a1>(dp, o);
  else if (o.type == "a2") rc = run<Test::struct_a2PubSubType, Test::struct_a2>(dp, o);
  else if (o.type == "float128")
    rc = run<Test::struct_primitive_float128PubSubType, Test::struct_primitive_float128>(dp, o);
  else if (o.type == "char8") rc = run<Test::struct_primitive_char8PubSubType, Test::struct_primitive_char8>(dp, o);
  else if (o.type == "byte") rc = run<Test::struct_primitive_bytePubSubType, Test::struct_primitive_byte>(dp, o);
  else std::printf("unknown type %s\n", o.type.c_str());
  dp->delete_contained_entities();
  DomainParticipantFactory::get_instance()->delete_participant(dp);
  return rc;
}
