# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# odds_peer against an installed OpenDDS (find_package(OpenDDS), prefix in
# CMAKE_PREFIX_PATH). ../opendds.sh configures it and sets
# ODDS_HAS_LEGACY_TCK when the installed RtpsDiscovery.h has
# use_legacy_type_consistency_kind.
cmake_minimum_required(VERSION 3.16)
project(odds_peer CXX)
set(CMAKE_CXX_STANDARD 17)
find_package(OpenDDS REQUIRED)
add_executable(odds_peer odds_peer.cpp)
opendds_target_sources(odds_peer live.idl)
# ../common: hex16.hpp, shared with the Fast DDS peer.
target_include_directories(odds_peer PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}/../common")
target_link_libraries(odds_peer OpenDDS::Rtps_Udp)
option(ODDS_HAS_LEGACY_TCK "RtpsDiscovery::use_legacy_type_consistency_kind exists" OFF)
if(ODDS_HAS_LEGACY_TCK)
  target_compile_definitions(odds_peer PRIVATE ODDS_HAS_LEGACY_TCK)
endif()
