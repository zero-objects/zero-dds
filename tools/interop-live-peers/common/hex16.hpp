// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// hex16, shared by the C++ peers of tools/interop-live-peers
// (opendds/odds_peer.cpp, fastdds/fdds_peer.cpp). Both CMakeLists.txt put
// this directory on the include path. A peer prints with it the 16 octets of
// the `long double` member of Test::struct_primitive_float128 as its type
// support left them in memory.
#ifndef ZERODDS_INTEROP_LIVE_PEERS_HEX16_HPP
#define ZERODDS_INTEROP_LIVE_PEERS_HEX16_HPP

#include <cstdio>
#include <string>

namespace live_peer {

// The 16 octets at p as 32 lowercase hex digits.
inline std::string hex16(const void* p)
{
  const unsigned char* b = static_cast<const unsigned char*>(p);
  char out[64];
  for (int i = 0; i < 16; ++i) {
    std::snprintf(out + 2 * i, 3, "%02x", b[i]);
  }
  return std::string(out, 32);
}

}  // namespace live_peer

#endif
