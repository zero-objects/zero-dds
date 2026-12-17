// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// typesupport.ts — what the browser DCPS client takes from a TypeSupport:
// the encapsulation header a sample of the type goes under, and how a
// received sample is decoded by the header it came under.
//
// `zerodds-idlc generate --lang typescript` emits a `<Type>TypeSupport`
// const per topic type (tools/idlc/src/typescript_support.rs). Besides
// `encode`/`decode` it carries `extensibility` (0 final, 1 appendable,
// 2 mutable) and `representation`, the DataRepresentationId its codec
// implements (DDS-XTypes 1.3 §7.6.3.1.1: 0 XCDR1, 2 XCDR2; `--encoding`
// of the generator). The body `encode` writes is framed by both: under
// XCDR2 an @appendable type with a DHEADER and a @mutable one with a
// DHEADER and an EMHEADER per member (§7.4.3.5), under XCDR1 an
// @appendable type as the bare members and a @mutable one as a parameter
// list. The header that names such a body follows from the same two fields
// (DDS-XTypes 1.3 §7.6.3.1.2, Table 60; the identifiers of DDSI-RTPS 2.5
// §10.5), little endian as the body:
//
//   representation  final   appendable  mutable
//   2 (XCDR2)       0x0007  0x0009      0x000b    CDR2 / D_CDR2 / PL_CDR2
//   0 (XCDR1)       0x0001  0x0001      0x0003    CDR / CDR / PL_CDR
//
// The big-endian identifier of each is the even one below it.

/// A TypeSupport as `zerodds-idlc generate --lang typescript` emits it (the
/// `<Type>TypeSupport` const), as far as the DCPS client reads it. The
/// generated const satisfies it structurally; a hand-written one has to
/// state `extensibility` and `representation` as well.
export interface TypeSupport<T> {
  /// The qualified IDL name of the type (`m::S`).
  readonly typeName: string;
  /// 0 `@final`, 1 `@appendable`, 2 `@mutable`.
  readonly extensibility: number;
  /// The DataRepresentationId `encode` writes and `decode` reads: 0 XCDR1,
  /// 2 XCDR2 (DDS-XTypes 1.3 §7.6.3.1.1).
  readonly representation: number;
  /// The body of `sample`, without encapsulation header.
  encode(sample: T, endian?: "le" | "be", representation?: number): Uint8Array;
  /// The sample `length` octets of `bytes` from `offset` hold.
  decode(
    bytes: Uint8Array,
    offset?: number,
    length?: number,
    endian?: "le" | "be",
    representation?: number,
  ): T;
  readonly isKeyed?: boolean;
  keyHash?(sample: T): Uint8Array;
}

/// The two fields of a TypeSupport the encapsulation header follows.
export interface WireForm {
  readonly extensibility: number;
  readonly representation: number;
}

/// The representation identifier of a sample of `form` (DDSI-RTPS 2.5
/// §10.5), little endian unless `bigEndian`. Throws a `RangeError` for an
/// extensibility other than 0, 1, 2 or a representation other than 0
/// (XCDR1) and 2 (XCDR2): there is no header for a body nobody states the
/// framing of.
export function representationIdentifier(form: WireForm, bigEndian = false): number {
  const byExtensibility = BIG_ENDIAN_IDENTIFIERS[form.representation];
  if (byExtensibility === undefined) {
    throw new RangeError(
      `representation ${form.representation} is neither 0 (XCDR1) nor 2 (XCDR2) (DDS-XTypes 1.3 §7.6.3.1.1)`,
    );
  }
  const identifier = byExtensibility[form.extensibility];
  if (identifier === undefined) {
    throw new RangeError(`extensibility ${form.extensibility} is none of 0 (final), 1 (appendable), 2 (mutable)`);
  }
  return bigEndian ? identifier : identifier | 0x0001;
}

/// The big-endian representation identifiers by representation (0 XCDR1,
/// 2 XCDR2) and extensibility (0 final, 1 appendable, 2 mutable),
/// DDSI-RTPS 2.5 §10.5: XCDR1 frames final and appendable alike (CDR) and
/// mutable as PL_CDR; XCDR2 has PLAIN_CDR2, DELIMITED_CDR2 and PL_CDR2.
const BIG_ENDIAN_IDENTIFIERS: Readonly<Record<number, readonly number[]>> = {
  0: [0x0000, 0x0000, 0x0002],
  2: [0x0006, 0x0008, 0x000a],
};

/// The four-octet encapsulation header of a sample of `form`: the
/// representation identifier big endian, then the options `00 00`
/// (DDSI-RTPS 2.5 §10.5).
export function encapsulationOf(form: WireForm, bigEndian = false): Uint8Array {
  const identifier = representationIdentifier(form, bigEndian);
  return new Uint8Array([identifier >> 8, identifier & 0xff, 0x00, 0x00]);
}

/// The DataRepresentationId a representation identifier names: 0 (XCDR1)
/// for `0x0000`..`0x0003`, 2 (XCDR2) for `0x0006`..`0x000b`.
export function representationOf(identifier: number): number {
  return identifier <= 0x0003 ? 0 : 2;
}

/// Decodes `bytes`, a body that came under the representation identifier
/// `identifier`, with `support`. The header has to name the format of the
/// support's own header in either byte order; a body of another format is
/// framed otherwise (a DHEADER, EMHEADERs, a parameter list, or none of
/// them) and is refused with an `Error` naming both, never read as the
/// support's.
export function decodeWithSupport<T>(
  support: TypeSupport<T>,
  bytes: Uint8Array,
  identifier: number,
): T {
  const own = representationIdentifier(support);
  if ((identifier & ~0x0001) !== (own & ~0x0001)) {
    throw new Error(
      `${support.typeName}: a sample under encapsulation ${hex4(identifier)}; ` +
        `the TypeSupport reads ${hex4(own & ~0x0001)} or ${hex4(own)}`,
    );
  }
  const endian = (identifier & 0x0001) === 0 ? "be" : "le";
  return support.decode(bytes, 0, bytes.length, endian, support.representation);
}

function hex4(identifier: number): string {
  return "0x" + identifier.toString(16).padStart(4, "0");
}
