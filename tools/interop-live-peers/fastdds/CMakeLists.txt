# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# fdds_peer against an installed Fast DDS 3 (find_package(fastdds 3) and
# fastcdr, prefix in CMAKE_PREFIX_PATH). The type support of live.idl is
# generated at configure time by the fastddsgen passed as -DFASTDDSGEN, which
# has to be the generator of that Fast DDS release (../fastdds.sh passes it).
cmake_minimum_required(VERSION 3.16)
project(fdds_peer CXX)
set(CMAKE_CXX_STANDARD 17)
find_package(fastcdr REQUIRED)
find_package(fastdds 3 REQUIRED)

if(NOT FASTDDSGEN)
  message(FATAL_ERROR "pass -DFASTDDSGEN=/path/to/fastddsgen")
endif()
set(GEN_DIR "${CMAKE_CURRENT_BINARY_DIR}/gen")
file(MAKE_DIRECTORY "${GEN_DIR}")
# From the IDL's own directory with a bare file name: some fastddsgen versions
# mirror a leading path component of the IDL below -d
# (tests/interop/ci/fastdds/CMakeLists.txt).
execute_process(
  COMMAND "${FASTDDSGEN}" -replace -d "${GEN_DIR}" live.idl
  WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
  RESULT_VARIABLE GEN_RC
  OUTPUT_VARIABLE GEN_OUT
  ERROR_VARIABLE GEN_ERR)
if(NOT GEN_RC EQUAL 0)
  message(FATAL_ERROR "fastddsgen failed (${GEN_RC}):\n${GEN_OUT}\n${GEN_ERR}")
endif()
message(STATUS "fastddsgen: ${GEN_OUT}")

add_executable(fdds_peer fdds_peer.cpp "${GEN_DIR}/livePubSubTypes.cxx" "${GEN_DIR}/liveTypeObjectSupport.cxx")
# ../common: hex16.hpp, shared with the OpenDDS peer.
target_include_directories(fdds_peer PRIVATE "${GEN_DIR}" "${CMAKE_CURRENT_SOURCE_DIR}/../common")
target_link_libraries(fdds_peer fastdds fastcdr)
target_compile_definitions(fdds_peer PRIVATE FDDS_PEER_FASTDDS_VERSION="${fastdds_VERSION}")
