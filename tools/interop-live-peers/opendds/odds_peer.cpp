// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// An OpenDDS peer for the types of live.idl, for the live measurements of
// tools/interop-live-peers (README.md there). Built by ../opendds.sh.
//
//   odds_peer pub|sub <type> -d <domain> [-x 1|2] [--tce default|allow|disallow]
//             [--legacy-tck] [--value V] [--secs S]
//
// <type>: a1, a2, float128, char8, byte (Test::struct_a1, ...), topic "test".
// --tce (reader): default leaves TypeConsistencyEnforcement at OpenDDS's
//   default (no PID 0x0074 in SEDP); allow sets ALLOW_TYPE_COERCION with
//   ignore_member_names = true (PID sent); disallow sets DISALLOW_TYPE_COERCION.
// --legacy-tck: RtpsDiscovery use_legacy_type_consistency_kind(true)
//   (OpenDDS >= 3.35 only; UseLegacyTypeConsistencyKind).
// --value: the sample (a1: x1; a2: x1,x2; float128: a decimal; char8: one
//   character; byte: 0..255).
// Prints MATCHED, INCONSISTENT_TOPIC, INCOMPATIBLE_QOS, WRITE, RECV lines.

#include "liveTypeSupportImpl.h"

#include <dds/DCPS/Marked_Default_Qos.h>
#include <dds/DCPS/RTPS/RtpsDiscovery.h>
#include <dds/DCPS/Service_Participant.h>
#include <dds/DCPS/transport/framework/TransportRegistry.h>
#include <dds/DCPS/transport/rtps_udp/RtpsUdp.h>
#include <dds/Version.h>

#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <thread>

namespace {

struct Opts {
  bool pub = false;
  std::string type;
  int domain = 0;
  int xcdr = 2;
  std::string tce = "default";
  bool legacy = false;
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

void fill(Test::struct_a1& s, const std::string& v) { s.x1 = std::atoi(v.c_str()); }
void fill(Test::struct_a2& s, const std::string& v)
{
  s.x1 = std::atoi(v.c_str());
  const std::string::size_type c = v.find(',');
  s.x2 = c == std::string::npos ? 0 : std::atoi(v.c_str() + c + 1);
}
void fill(Test::struct_primitive_float128& s, const std::string& v)
{
  const long double ld = std::strtold(v.c_str(), 0);
#ifdef ACE_CDR_LONG_DOUBLE_ASSIGNMENT
  ACE_CDR_LONG_DOUBLE_ASSIGNMENT(s.x1, ld);
#else
  s.x1 = ld;
#endif
}
void fill(Test::struct_primitive_char8& s, const std::string& v) { s.x1 = v.empty() ? 0 : v[0]; }
void fill(Test::struct_primitive_byte& s, const std::string& v)
{
  s.x1 = static_cast<CORBA::Octet>(std::atoi(v.c_str()));
}

std::string show(const Test::struct_a1& s) { return "x1=" + std::to_string(s.x1); }
std::string show(const Test::struct_a2& s)
{
  return "x1=" + std::to_string(s.x1) + " x2=" + std::to_string(s.x2);
}
std::string show(const Test::struct_primitive_float128& s)
{
  const long double v = s.x1;
  char buf[96];
  std::snprintf(buf, sizeof buf, "x1=%.21Lg", v);
  return std::string(buf) + " octets(memory)=" + hex16(&s.x1);
}
std::string show(const Test::struct_primitive_char8& s)
{
  return "x1=" + std::to_string(static_cast<int>(static_cast<unsigned char>(s.x1)));
}
std::string show(const Test::struct_primitive_byte& s)
{
  return "x1=" + std::to_string(static_cast<int>(s.x1));
}

DDS::DataRepresentationId_t representation(const Opts& o)
{
  return o.xcdr == 1 ? DDS::XCDR_DATA_REPRESENTATION : DDS::XCDR2_DATA_REPRESENTATION;
}

void check_topic(DDS::Topic_ptr topic, CORBA::Long& last)
{
  DDS::InconsistentTopicStatus its;
  if (topic->get_inconsistent_topic_status(its) == DDS::RETCODE_OK && its.total_count != last) {
    last = its.total_count;
    std::printf("INCONSISTENT_TOPIC total_count=%d\n", its.total_count);
  }
}

template <typename T>
int run(DDS::DomainParticipant_ptr dp, const Opts& o)
{
  typedef OpenDDS::DCPS::DDSTraits<T> Traits;
  typedef typename Traits::TypeSupportImplType TSImpl;
  typedef typename Traits::DataWriterType DW;
  typedef typename Traits::DataReaderType DR;
  typedef typename Traits::MessageSequenceType Seq;

  typename Traits::TypeSupportType::_var_type ts = new TSImpl;
  if (ts->register_type(dp, "") != DDS::RETCODE_OK) {
    std::printf("ERROR register_type\n");
    return 1;
  }
  CORBA::String_var type_name = ts->get_type_name();
  DDS::Topic_var topic = dp->create_topic("test", type_name.in(), TOPIC_QOS_DEFAULT, 0, 0);
  if (!topic) {
    std::printf("ERROR create_topic\n");
    return 1;
  }
  std::printf("TYPE %s TOPIC test\n", type_name.in());
  CORBA::Long last_its = 0;
  const auto end = std::chrono::steady_clock::now() + std::chrono::seconds(o.secs);

  if (o.pub) {
    DDS::Publisher_var pub = dp->create_publisher(PUBLISHER_QOS_DEFAULT, 0, 0);
    DDS::DataWriterQos qos;
    pub->get_default_datawriter_qos(qos);
    qos.reliability.kind = DDS::RELIABLE_RELIABILITY_QOS;
    qos.representation.value.length(1);
    qos.representation.value[0] = representation(o);
    DDS::DataWriter_var w = pub->create_datawriter(topic, qos, 0, 0);
    typename DW::_var_type dw = DW::_narrow(w.in());
    if (!dw) {
      std::printf("ERROR create_datawriter\n");
      return 1;
    }
    T sample;
    std::memset(&sample, 0, sizeof sample);
    fill(sample, o.value);
    std::printf("SAMPLE %s\n", show(sample).c_str());
    CORBA::Long last_match = 0, last_iq = 0;
    int written = 0, tick = 0;
    while (std::chrono::steady_clock::now() < end) {
      DDS::PublicationMatchedStatus pm;
      if (w->get_publication_matched_status(pm) == DDS::RETCODE_OK && pm.total_count != last_match) {
        last_match = pm.total_count;
        std::printf("MATCHED current_count=%d total_count=%d\n", pm.current_count, pm.total_count);
      }
      DDS::OfferedIncompatibleQosStatus iq;
      if (w->get_offered_incompatible_qos_status(iq) == DDS::RETCODE_OK && iq.total_count != last_iq) {
        last_iq = iq.total_count;
        std::printf("INCOMPATIBLE_QOS last_policy_id=%d\n", iq.last_policy_id);
      }
      check_topic(topic, last_its);
      if (pm.current_count > 0 && ++tick % 5 == 0) {
        if (dw->write(sample, DDS::HANDLE_NIL) == DDS::RETCODE_OK) {
          std::printf("WRITE %d\n", ++written);
        }
      }
      std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }
  } else {
    DDS::Subscriber_var sub = dp->create_subscriber(SUBSCRIBER_QOS_DEFAULT, 0, 0);
    DDS::DataReaderQos qos;
    sub->get_default_datareader_qos(qos);
    qos.reliability.kind = DDS::RELIABLE_RELIABILITY_QOS;
    qos.representation.value.length(1);
    qos.representation.value[0] = representation(o);
    if (o.tce == "allow") {
      qos.type_consistency.kind = DDS::ALLOW_TYPE_COERCION;
      qos.type_consistency.ignore_member_names = true;
    } else if (o.tce == "disallow") {
      qos.type_consistency.kind = DDS::DISALLOW_TYPE_COERCION;
    }
    std::printf("TCE kind=%d ignore_member_names=%d ignore_sequence_bounds=%d "
                "ignore_string_bounds=%d prevent_type_widening=%d force_type_validation=%d\n",
                static_cast<int>(qos.type_consistency.kind), qos.type_consistency.ignore_member_names,
                qos.type_consistency.ignore_sequence_bounds, qos.type_consistency.ignore_string_bounds,
                qos.type_consistency.prevent_type_widening, qos.type_consistency.force_type_validation);
    DDS::DataReader_var r = sub->create_datareader(topic, qos, 0, 0);
    typename DR::_var_type dr = DR::_narrow(r.in());
    if (!dr) {
      std::printf("ERROR create_datareader\n");
      return 1;
    }
    CORBA::Long last_match = 0, last_iq = 0;
    int received = 0;
    while (std::chrono::steady_clock::now() < end) {
      DDS::SubscriptionMatchedStatus sm;
      if (r->get_subscription_matched_status(sm) == DDS::RETCODE_OK && sm.total_count != last_match) {
        last_match = sm.total_count;
        std::printf("MATCHED current_count=%d total_count=%d\n", sm.current_count, sm.total_count);
      }
      DDS::RequestedIncompatibleQosStatus iq;
      if (r->get_requested_incompatible_qos_status(iq) == DDS::RETCODE_OK && iq.total_count != last_iq) {
        last_iq = iq.total_count;
        std::printf("INCOMPATIBLE_QOS last_policy_id=%d\n", iq.last_policy_id);
      }
      check_topic(topic, last_its);
      Seq data;
      DDS::SampleInfoSeq info;
      if (dr->take(data, info, DDS::LENGTH_UNLIMITED, DDS::ANY_SAMPLE_STATE, DDS::ANY_VIEW_STATE,
                   DDS::ANY_INSTANCE_STATE) == DDS::RETCODE_OK) {
        for (CORBA::ULong i = 0; i < data.length(); ++i) {
          if (info[i].valid_data) {
            std::printf("RECV %d %s\n", ++received, show(data[i]).c_str());
          }
        }
        dr->return_loan(data, info);
      }
      std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }
    std::printf("RECEIVED %d\n", received);
  }
  return 0;
}

}  // namespace

int ACE_TMAIN(int argc, ACE_TCHAR* argv[])
{
  std::setvbuf(stdout, 0, _IOLBF, 0);
  DDS::DomainParticipantFactory_var dpf = TheParticipantFactoryWithArgs(argc, argv);
  Opts o;
  if (argc < 3) {
    std::printf("usage: odds_peer pub|sub <type> -d <domain> [-x 1|2] [--tce K] [--legacy-tck] "
                "[--value V] [--secs S]\n");
    return 2;
  }
  o.pub = std::strcmp(argv[1], "pub") == 0;
  o.type = argv[2];
  for (int i = 3; i < argc; ++i) {
    const std::string a = argv[i];
    const bool more = i + 1 < argc;
    if (a == "-d" && more) o.domain = std::atoi(argv[++i]);
    else if (a == "-x" && more) o.xcdr = std::atoi(argv[++i]);
    else if (a == "--tce" && more) o.tce = argv[++i];
    else if (a == "--legacy-tck") o.legacy = true;
    else if (a == "--value" && more) o.value = argv[++i];
    else if (a == "--secs" && more) o.secs = std::atoi(argv[++i]);
    else {
      std::printf("unknown argument %s\n", a.c_str());
      return 2;
    }
  }
  std::printf("OpenDDS %s %s type=%s domain=%d xcdr=%d tce=%s legacy_tck=%d\n", OPENDDS_VERSION,
              o.pub ? "pub" : "sub", o.type.c_str(), o.domain, o.xcdr, o.tce.c_str(), o.legacy);

  OpenDDS::RTPS::RtpsDiscovery_rch disc =
    OpenDDS::DCPS::make_rch<OpenDDS::RTPS::RtpsDiscovery>("LiveDisc");
#ifdef ODDS_HAS_LEGACY_TCK
  disc->use_legacy_type_consistency_kind(o.legacy);
  std::printf("use_legacy_type_consistency_kind=%d\n", disc->use_legacy_type_consistency_kind());
#else
  if (o.legacy) {
    std::printf("ERROR --legacy-tck needs OpenDDS >= 3.35\n");
    return 2;
  }
#endif
  TheServiceParticipant->add_discovery(OpenDDS::DCPS::static_rchandle_cast<OpenDDS::DCPS::Discovery>(disc));
  TheServiceParticipant->set_default_discovery(disc->key());
  OpenDDS::DCPS::TransportConfig_rch config = TheTransportRegistry->create_config("live_config");
  OpenDDS::DCPS::TransportInst_rch inst = TheTransportRegistry->create_inst("live_rtps", "rtps_udp");
  config->instances_.push_back(inst);
  TheTransportRegistry->global_config(config);

  DDS::DomainParticipant_var dp = dpf->create_participant(o.domain, PARTICIPANT_QOS_DEFAULT, 0, 0);
  if (!dp) {
    std::printf("ERROR create_participant\n");
    return 1;
  }
  int rc = 2;
  if (o.type == "a1") rc = run<Test::struct_a1>(dp, o);
  else if (o.type == "a2") rc = run<Test::struct_a2>(dp, o);
  else if (o.type == "float128") rc = run<Test::struct_primitive_float128>(dp, o);
  else if (o.type == "char8") rc = run<Test::struct_primitive_char8>(dp, o);
  else if (o.type == "byte") rc = run<Test::struct_primitive_byte>(dp, o);
  else std::printf("unknown type %s\n", o.type.c_str());
  dp->delete_contained_entities();
  dpf->delete_participant(dp);
  TheServiceParticipant->shutdown();
  return rc;
}
