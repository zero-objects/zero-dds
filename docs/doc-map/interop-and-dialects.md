# Interop und Dialekte

Diese Seite beschreibt, wie ZeroDDS an ein laufendes System eines anderen Vendors auf dem Wire angeschlossen wird: Domain und Ports, Discovery, Vendor-IDs und vendorspezifische Parameter-IDs, Typkompatibilität (TypeObject, TypeLookup, Extensibility, XCDR1/XCDR2, Big Endian), Security-Interop, und alle Schalter, die das Wire-Verhalten an einen Peer anpassen. Für jeden Schalter stehen Name, Ort (Laufzeit-Einstellung, `zerodds-idlc`-Flag, Werkzeug-Flag, API), Werte, Standard, zuständiger Peer und Beleg. Grundlage ist der Code auf `main`. Aussagen, die nur aus einer Doku-Datei oder einem Code-Kommentar stammen, sind mit „(laut Doku)“ bzw. „(laut Code-Kommentar)“ markiert. Die Umstellung einer Anwendung steht in [migration.md](migration.md).

Verwandte Seiten: [README.md](README.md) · [architecture.md](architecture.md) · [crates-core.md](crates-core.md) · [crates-bridges-services.md](crates-bridges-services.md) · [crates-languages-codegen.md](crates-languages-codegen.md) · [config.md](config.md) · [cli-options.md](cli-options.md) · [tools-and-man.md](tools-and-man.md) · [system-setup.md](system-setup.md) · [security.md](security.md) · [migration.md](migration.md) · [interop-and-dialects.md](interop-and-dialects.md) · [ros2.md](ros2.md)

## 1 Ergebnis in Kürze

- **Discovery und Ports** folgen DDSI-RTPS 2.5 §9.6.1.4.1 ohne Abweichung; die Parameter PB, DG, PG und d0–d3 der Formel sind die Einstellungen `ports.*`, Standard sind die Werte der Spezifikation (`crates/rtps/src/wire_types.rs:1015–1154`, `PortMapping::SPEC` bei `:1055`; gelesen in `crates/dcps/src/runtime.rs:4450–4467`).
- **Zehn Laufzeit-Einstellungen** passen das Wire an einen Peer an: `wire.data_representation_offer`, `wire.data_representation_match`, `wire.rtps_dialect`, `wire.codec_dialect`, `wire.big_endian`, `wire.long_double_format`, `xtypes.key_member_bounds`, `xtypes.type_consistency_absent`, `xtypes.type_consistency_kind_encoding`, `xtypes.key_must_understand` (`crates/dcps/src/runtime.rs:3034–3238`, Tabelle `SETTINGS`). In der Praxis wird fast nur `wire.data_representation_offer` gebraucht.
- **CDR-Dialekte für generierten Code.** Die dreizehn Dialekte (`zerodds_ast_layout::Dialect`) und ihre Achsen erreicht generierter Anwendungscode über `zerodds-idlc generate --dialect <name>` und `--<achse> <wert>` (`tools/idlc/src/main.rs:601`) und über `zerodds-build` (`Config::dialect`, `Config::axis`, `crates/zerodds-build/src/lib.rs:283`, `:325`); Standard ist `specification`. Namen und Werte der Achsen-Flags stehen einmal in `crates/ast-layout/src/axes.rs` (`AXES`, 26 Flags) und gelten gleich für `wireprobe-zerodds` und die `wireprobe-zerodds-*-gen`. Die reflektiven Laufzeit-Codecs lesen und schreiben im Dialekt der Einstellung `wire.codec_dialect` (`ZERODDS_CODEC_DIALECT`, Standard `specification`): Body-Prüfung und Key-Ableitung der Sprach-Bindings (`SerializedTypeSupport`, gesetzt in `create_serialized_topic` und beim Key-Hash-Aufbau im Runtime), webdds-bridge (Gateway und RPC), ROS-2-Dynamic-Typesupport (`crates/rmw-zerodds-shim/src/dynamic.rs`, einmal pro Prozess aus denselben Konfigurationsschichten), und als Voreinstellung `zerodds-spy`/`zerodds-record --dialect`. Sie ist der Dialekt, in dem die Typen der Anwendung generiert sind; wie `wire.rtps_dialect` wird sie konfiguriert und nicht aus der Vendor-ID eines Peers abgeleitet. Unverändert in der Spezifikation: `wire-probe::probe`/`unprobe` (Kurzform-API) und `omg-xtypes-test-main`.
- **Der für Anwendungen relevante IDL-Schalter** ist `zerodds-idlc --default-extensibility` (Cyclone: `final`).
- **Einige Anpassungen geschehen automatisch** anhand der Vendor-ID des Peers (OpenDDS-Handshake, eProsima-PID 0x800f, Cyclone-ROS-Services, die vendorspezifischen SPDP-Flags von OpenDDS und Cyclone für die TypeConsistencyEnforcement, 3.2) oder fest für alle Peers (INFO_DST in SEDP und `VolatileSecure`).
- **Gemessen** sind Cyclone DDS 11.0.1, Fast DDS 3.6.1, OpenDDS 3.34.0 und RTI Connext 7.7.0 live und auf Serialisierungsebene; OpenSplice CE 6.9 live (OMG `dds-rtps`, `-x 1`) und auf Serialisierungsebene (191 Zellen mit Oktetten, Dialekt `opensplice`); HDDS 1.4.8 live (OMG `dds-rtps`) und mit `hddsgen` 1.2.0 auf Serialisierungsebene (`tools/interop-results/src/systems.rs`, `documentation/07-migration/from-opensplice.md`).

## 2 Domain, Ports, Discovery

### 2.1 Ports

| Größe | Wert | Formel | Belegstelle |
|---|---|---|---|
| SPDP-Multicast-Gruppe | `239.255.0.1` | – | `wire_types.rs:1016` (`SPDP_DEFAULT_MULTICAST_ADDRESS`) |
| SPDP-Multicast-Port | 7400 + 250·D | `PB + DG·D + d0` | `wire_types.rs:1122` |
| SPDP-Unicast-Port | 7410 + 250·D + 2·P | `PB + DG·D + d1 + PG·P` | `wire_types.rs:1132` |
| User-Multicast-Port | 7401 + 250·D | `PB + DG·D + d2` | `wire_types.rs:1142` |
| User-Unicast-Port | 7411 + 250·D + 2·P | `PB + DG·D + d3 + PG·P` | `wire_types.rs:1152` |

D = Domain-ID, P = Participant-Index. ZeroDDS belegt den ersten freien Index 0..119 (`crates/dcps/src/runtime.rs:9147–9165`); sind alle belegt, fällt es auf einen ephemeren Port zurück und ist dann nur über Multicast auffindbar (Kommentar `runtime.rs:9141`). Die Multicast-Gruppe ist über `discovery.spdp_multicast_group` änderbar, PB, DG, PG und d0–d3 über `ports.*`; die Tabelle zeigt die Standardwerte.

### 2.2 Discovery-Einstellungen für fremde Netze

| Einstellung | Umgebung | Werte | Standard | Wirkung |
|---|---|---|---|---|
| `discovery.peers` | `ZERODDS_PEERS` | Liste `ip` oder `ip:port` | leer | Unicast-SPDP zusätzlich zu Multicast; `ip` ohne Port wird auf die SPDP-Unicast-Ports der ersten N Indizes erweitert (`runtime.rs:5114–5162`) |
| `discovery.max_peer_participants` | `ZERODDS_MAX_PEER_PARTICIPANTS` | 1..120 | 10 | N aus der Zeile darüber; Entsprechung zu Cyclones `MaxAutoParticipantIndex` (Kommentar `runtime.rs:5114`) |
| `discovery.no_multicast` | `ZERODDS_NO_MULTICAST` | `true`/`false` | `false` | kein einziges SPDP-Multicast-Paket (`runtime.rs:1851–1856`) |
| `discovery.multicast_allowlist` | `ZERODDS_MULTICAST_ALLOWLIST` | IPv4-Multicast-Adressen | leer | siehe [config.md](config.md) |
| `transport.interface` | `ZERODDS_INTERFACE` | IPv4-Adresse | automatisch | alle IP-Sockets binden an diese Adresse (Kommentar `runtime.rs:9143–9146`, Vergleich mit Cyclone `NetworkInterface`) |
| `discovery.initial_announce_count`, `discovery.initial_announce_period_ms` | `ZERODDS_INITIAL_ANNOUNCE_*` | Ganzzahlen | 10, 200 ms (`runtime.rs:253–256`) | SPDP-Folge beim Start |
| `discovery.spdp_period_ms` | `ZERODDS_SPDP_PERIOD_MS` | ms > 0 | 30000 (`runtime.rs:166`); bei einer Lease unter 90 s ein Drittel der Lease, mindestens 100 ms (`default_spdp_period_for`, `:6557`; in Rust `RuntimeConfig::spdp_period()`) | SPDP-Periode |
| `discovery.server` | `ZERODDS_DISCOVERY_SERVER` | `true`/`false` | `false` | eigener SPDP-Relay; SEDP bleibt Peer-zu-Peer (`runtime.rs:1858–1868`). Kein Client für das Fast-DDS-Discovery-Server-Protokoll |

Vorgefertigte Profile in Rust: `RuntimeConfig::ros_defaults()` (`[XCDR1, XCDR2]`), `RuntimeConfig::multi_robot()` (ohne Multicast, Lease 300 s) (`runtime.rs:4872–4922`).

### 2.3 Antwort auf ein neues SPDP

Beim ersten Beacon eines neuen Participants antwortet ZeroDDS sofort. Achse `SpdpResponseTargets` (`crates/rtps/src/dialect.rs`):

| Wert | Ziel | Wer ihn braucht |
|---|---|---|
| `AnnouncedLocatorsAndBeaconSource` (Standard) | annoncierte Locators und Absenderadresse | OpenDDS 3.34.0 unter `rtps_protection != NONE`; gemessen 0/5 mit dem anderen Wert, 5/5 mit diesem (laut Code-Kommentar) |
| `AnnouncedLocatorsOnly` | nur annoncierte Locators | Relay- und NAT-Szenarien; Cyclone und Fast DDS werden von beiden Werten erreicht (26/26, laut Code-Kommentar) |

Gesetzt über `wire.rtps_dialect` (6.1.3): `cyclone` und `fastdds` wählen `AnnouncedLocatorsOnly`, `maximally-interoperable` und `opendds` den Standard.

## 3 Vendor-IDs und vendorspezifische Parameter-IDs

### 3.1 Vendor-IDs

| Konstante | Wert | Belegstelle |
|---|---|---|
| `VendorId::ZERODDS` | `0x01F0` (Übergangswert, nicht in der OMG-Liste) | `crates/rtps/src/wire_types.rs:87–101` |
| `VendorId::OPENDDS` | `0x0103` | `wire_types.rs:104` |
| `VendorId::FASTDDS` | `0x010F` | `wire_types.rs:107` |
| `VendorId::CYCLONE` | `0x0110` | `wire_types.rs:110` |
| RTI | `0x0101`, nur in Tests (`crates/rtps/src/publication_data.rs:1977`, `:2032`) | – |

### 3.2 Vendorspezifische PIDs

DDSI-RTPS 2.5 §9.4.2.11.2 Tabelle 9.6 gibt den Bereich ab `0x8000` allen Vendoren gemeinsam; ein solcher PID bedeutet, was der sendende Vendor festlegt (`crates/rtps/src/parameter_list.rs:761`, `publication_data.rs:1216–1236`).

| PID | Name | Richtung | Regel | Belegstelle |
|---|---|---|---|---|
| `0x8001` | `SHM_LOCATOR` | ZeroDDS schreibt ihn in eigene Announcements; kein Leser im Code (laut Code-Kommentar) | Same-Host-Locator, ohne Must-Understand-Bit | `parameter_list.rs:231–247` |
| `0x8002` | `PID_ZERODDS_TYPE_ID` | ZeroDDS schreibt nur unter eigener Vendor-ID; gelesen nur von `VendorId::ZERODDS` | RTI 7.7.0 sendet einen eigenen `0x8002`; früher als `TK_BOOLEAN` gelesen, alle RTI-Endpoints abgelehnt | `publication_data.rs:689–706`, `:1004–1043`, `subscription_data.rs:482` |
| `0x800f` | eProsima `PID_RELATED_SAMPLE_IDENTITY` | ZeroDDS schreibt ihn neben `0x0083` bei jeder Antwort mit Bezug; gelesen nur von Fast DDS und ZeroDDS | Fast DDS 2.6 liest nur `0x800f` | `crates/rtps/src/inline_qos.rs:119–127`, `crates/dcps/src/runtime.rs:11167–11175`, `:17854–17862` |
| `0x801c` | Cyclone `PID_CYCLONE_REQUESTS_KEYHASH` | ZeroDDS sendet ihn nicht; fehlt `PID_KEY_HASH`, berechnet der Reader den KeyHash aus seinem Typ | Cyclone sendet `PID_KEY_HASH` nur an Reader mit diesem PID | `crates/dcps/src/runtime.rs:25692` (`compute_alive_key_material`) |
| `0xB005` | OpenDDS `PID_OPENDDS_PARTICIPANT_FLAGS` | ZeroDDS liest ihn im SPDP nur unter der Vendor-ID OpenDDS (`0x0103`) und schreibt ihn nicht | Bit `0x10` (`PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND`): `TypeConsistencyKind` nach Annex D nummeriert; ohne das Bit liest ZeroDDS die PID 0x0074 der Reader dieses Participants mit 1 = DISALLOW, 2 = ALLOW (6.1.8). OpenDDS 3.34.0 sendet 3 (Mitschnitt `crates/discovery/tests/fixtures/vendor-discovery/opendds.frames`) | `crates/rtps/src/vendor_participant_flags.rs`, `crates/discovery/src/spdp.rs` |
| `0x8007` | Cyclone `PID_ADLINK_PARTICIPANT_VERSION_INFO` | ZeroDDS liest das zweite Wort (`flags`) im SPDP nur unter der Vendor-ID Eclipse (`0x0110`) und schreibt ihn nicht | Bit `0x40` (`DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW`, Cyclone nach PR #2517): ein Reader ohne PID 0x0074 gilt als DISALLOW_TYPE_COERCION, ohne das Bit als ALLOW_TYPE_COERCION (6.1.6). Cyclone DDS 11.0.1 sendet `flags` = 0 (Mitschnitt `…/vendor-discovery/cyclone.frames`) | `crates/rtps/src/vendor_participant_flags.rs`, `crates/discovery/src/spdp.rs` |
| `0x0D00` | `PID_VENDOR_TRACE_CONTEXT` | ZeroDDS schreibt, im Standardbereich ohne Must-Understand-Bit | fremde Empfänger ignorieren ihn | `parameter_list.rs:257–263` |

Must-Understand: Ein unbekannter PID mit Bit `0x4000` verwirft die Nachricht (`parameter_list.rs:758`, `validate_must_understand_in_data_pipeline` in `crates/rtps/src/datagram.rs:743`, `:789`, `:896`). `PID_DOMAIN_TAG` (`0x4014`) ist Standard-PID: ZeroDDS sendet ihn bei gesetztem `discovery.domain_tag` und ignoriert Participants mit anderem Tag (`participant_data.rs`, `handle_spdp_datagram`).

### 3.3 Wo die Vendor-ID das Verhalten steuert

Die Regel für RTPS-Dialekte lautet „configured, never inferred“ (`crates/rtps/src/dialect.rs`, Modulkopf; `runtime.rs:11539–11547`). Davon unabhängig liest der Code die Vendor-ID an diesen Stellen:

| Stelle | Bedingung | Wirkung |
|---|---|---|
| `publication_data.rs:1027`, `subscription_data.rs:482` | Peer ≠ ZeroDDS | `0x8002` wird nicht gelesen, Typidentität aus `PID_TYPE_INFORMATION` |
| `runtime.rs:11170–11175` (`speaks_eprosima_pids`) | Peer = Fast DDS oder ZeroDDS | `0x800f` wird als Related Sample Identity gelesen |
| `crates/discovery/src/security/stack.rs:1098–1103` (`prime_plugin`, aufgerufen in `begin_handshake_with` `:1025` und `on_stateless_message` `:1694`) | Peer = OpenDDS, nur mit `security.algo_name_nul: by_vendor` | NUL-terminierte `c.dsign_algo`/`c.kagree_algo` im Handshake; der Standard `spec` schreibt das NUL für jeden Peer (`crates/security/src/vendor_forms.rs:47–53`) |
| `crates/rmw-zerodds-shim/src/services.rs:425–433`, `:891` | Server = Cyclone | ROS-2-Service-Sonderweg für `rmw_cyclonedds` |
| `crates/discovery/src/sedp/stack.rs` (`on_participant_discovered`), `crates/dcps/src/runtime.rs` (`remote_reader_consistency`, `AbsentTypeConsistency::policy_for`) | Peer = OpenDDS oder Cyclone, Flags aus `0xB005`/`0x8007` (3.2) | Nummerierung von `TypeConsistencyKind` in der PID 0x0074 seiner Subscriptions; mit `xtypes.type_consistency_absent: vendor` (Standard) die Policy eines seiner Reader ohne PID 0x0074 (6.1.6, 6.1.8) |

## 4 Typkompatibilität

### 4.1 TypeObject und TypeLookup

- ZeroDDS annonciert Typinformation, wenn der Writer oder Reader mit TypeObject angelegt wurde (Rust-`DdsType`, C `*_create_typed`). Die plain C-Funktionen `*_create` annoncieren `TypeIdentifier::None` (`crates/zerodds-c-api/README.md`, „Type model“).
- Fremde Announcements: `PID_TYPE_INFORMATION` wird in einen vergleichbaren `TypeIdentifier` übersetzt; bei einem Parse-Fehler bleibt der Rohblock erhalten und die Match-Ebene meldet das (`publication_data.rs:1046–1055`).
- TypeLookup-Server und -Client laufen in jeder `DcpsRuntime` (`runtime.rs:8372–8381`, `:9560–9562`). Der Server liefert den Abschluss aller per Hash benannten Abhängigkeiten, weil RTI Connext 7.7.0 die COMPLETE-Form anfragt und die Abhängigkeiten mit erwartet (`crates/discovery/src/type_lookup/server.rs:116–286`, laut Code-Kommentar). Cyclone-Belege: die `(TypeLookup)`-Zellen von `tests/interop/ci/run_vendor.sh cyclone`; lokal `crates/discovery/tests/type_lookup_requests.rs`, `cyclone_typelookup_responder.rs`.
- TypeLookup-Anfragen (XTypes 1.3 §7.6.3.3.4, OMG-Issue DDSXTY14-53: welche GUID im `instanceName` steht, lässt die Spec offen): Der Server vergleicht die ersten 24 Hexziffern hinter `dds.builtin.TOS.` ohne Rücksicht auf Groß- und Kleinschreibung; was danach folgt, liest er nicht (`type_lookup_request_addressee` in `crates/dcps/src/runtime.rs`). Beantwortet wird eine Anfrage, die das GUID-Präfix dieses Teilnehmers oder des Absenders nennt. Formen: ZeroDDS `<Präfix>000001c1` (ENTITYID_PARTICIPANT), Fast DDS `<Präfix>000003c2` oder `<Präfix>000004c2`, die Entity-ID des SEDP-Writers, der den Endpunkt angekündigt hat (laut Code-Kommentar), Dust DDS 0.16.0 das Präfix des Absenders (gemessen); OpenDDS `master` (#5319) vergleicht ebenfalls die ersten 24 Ziffern (laut Code-Kommentar). 24 Nullen nennen keinen Teilnehmer: Eine solche Anfrage wird nur beantwortet, wenn der Server einen der angefragten Typen kennt (`TypeLookupServer::knows_any`, `crates/discovery/src/type_lookup/server.rs`), sonst übergangen mit dem Ereignis `typelookup.request.ignored`. Ein anderes Präfix oder ein Name ohne 24 Hexziffern wird abgelehnt. Tests: `crates/dcps/src/runtime.rs::tests::xtypes_7_6_3_3_4_a_request_naming_this_prefix_or_its_sender_is_for_this_service`, `…::xtypes_7_6_3_3_4_a_request_naming_the_null_guid_is_answered_only_for_a_known_type`, `…::xtypes_7_6_3_3_4_a_type_lookup_request_naming_a_foreign_prefix_is_refused`, `crates/dcps/tests/type_lookup_e2e.rs::xtypes_7_6_3_3_4_a_request_naming_the_null_guid_is_answered_only_for_a_known_type`.
- OpenDDS verlangt standardmäßig vollständige XTypes-Information vom Remote-Writer; gegen ZeroDDS-Writer ohne TypeObject ist dort `use_xtypes=no` zu setzen (Kommentar `tests/perf/dds-roundtrip-bench/opendds_rtps.ini`).
- Key-Member und `IS_MUST_UNDERSTAND`: XTypes 1.3 §7.2.2.4.4.4.8 macht jeden Key-Member zu einem Must-understand-Member, DDS-XTypes 1.4 Beta 1 §7.3.3.4 (Auflösung von DDSXTY14-64) kodiert das im Flag; ZeroDDS setzt es. Der `idlc` von Cyclone DDS 0.10.5 setzt es, der von 11.0.1 und von `master` nicht (gemessen an `ShapeType.color` der OMG-Suite: `0x31` und `0x21`); gegen einen Cyclone-Reader mit Typbibliothek, der keine PID 0x0074 ankündigt, siehe 6.1.6 und 6.1.7. Die von fastddsgen für Fast DDS 3.6.1 und von opendds_idl für OpenDDS 3.35 erzeugte Typunterstützung setzt es nur bei geschriebenem `@must_understand` (gemessen mit `@final struct KeyedPointA { @key long id; long value; }`: beide Reader kündigen dieselbe minimale Kennung an, die getTypes-Antwort von OpenDDS trägt die Member-Flags `0x0021`), Der Reader von OpenDDS kündigt mit der Standard-Policy keine PID 0x0074 an; Fast DDS schreibt sie für jeden Reader, mit ALLOW_TYPE_COERCION und den Standardwerten der Policy (SEDP-Mitschnitt in `crates/discovery/tests/fixtures/vendor-discovery/`, Kommentar an `TypeConsistencyEnforcement::to_bytes_le` in `crates/types/src/qos.rs`). Ein ZeroDDS-Writer, der seine TypeInformation ankündigt, lehnte beide Reader unter dem früheren Standard `xtypes.type_consistency_absent: disallow` ab (gemessen; beim OpenDDS-Reader `DISALLOW_TYPE_COERCION`, die minimalen Kennungen unterscheiden sich; warum der Fast-DDS-Reader trotz angekündigtem ALLOW_TYPE_COERCION abgelehnt wurde, ist hier nicht festgehalten) und matcht sie mit `xtypes.key_must_understand: implied` (6.1.7) oder mit `@must_understand` am Key in der IDL der Gegenseite (`tools/dispose-reader/fastdds/KeyedPointA.idl`, `…/opendds/KeyedPointA.idl`). Unter dem Standard `vendor` gilt für den OpenDDS-Reader ALLOW_TYPE_COERCION (6.1.6); ob er dann ohne `implied` matcht, ist nicht gemessen. Die `shape_main`-Programme der OMG-Suite `dds-rtps` von Fast DDS und OpenDDS kündigen keine TypeInformation an und matchen über den Typnamen.
- Key-Member-Grenzen (XTypes 1.3 Tabelle 19): Einstellung `xtypes.key_member_bounds`, 6.1.5.

### 4.2 Extensibility und Encapsulation

Der Writer setzt den Encapsulation-Header nach erstem angebotenem Format und deklarierter Extensibility (`crates/dcps/src/runtime.rs:714–893`, `crates/dcps/src/publisher.rs:3585–3603`):

| Repräsentation | `@final` | `@appendable` | `@mutable` |
|---|---|---|---|
| XCDR1 LE | `0x0001` CDR_LE | `0x0001` CDR_LE | `0x0003` PL_CDR_LE |
| XCDR2 LE | `0x0007` PLAIN_CDR2_LE | `0x0009` D_CDR2_LE | `0x000b` PL_CDR2_LE |
| Big Endian | jeweils ID − 1 (`0x0000`, `0x0002`, `0x0006`, `0x0008`, `0x000a`) | | |

Der Reader dekodiert nach dem empfangenen Header, einschließlich Big Endian (`crates/dcps/src/subscriber.rs:56–79`). Gemessene Writer-Formen der Vendoren (laut Doku, `docs/spec-coverage/cross-vendor-validation.md`, „What each writer puts on the wire“): Cyclone `@final` XCDR1, extensible XCDR2; Fast DDS und RTI alles XCDR1, `@mutable` als PL_CDR; OpenDDS alles XCDR2.

Füllbytes am Ende der Nutzlast (XTypes 1.3 §7.6.3.1.2): Der Writer füllt auf ein Vielfaches von vier auf und schreibt die Anzahl in die zwei niedrigsten Bits der Options. Der Reader zieht diese Anzahl nur ab, wenn die Nutzlast ein Vielfaches von vier Oktetten lang ist, sonst liest er 0 (`padding_present`, `crates/wire-codec/src/decode.rs`). OpenDDS bis 3.34 setzt die Anzahl, ohne die Oktette zu schreiben: ein `@final struct { octet x; }` kommt als `00 07 00 03 AB` an und wurde bis zu dieser Änderung verworfen; OpenDDS `master` (#5306) und Fast CDR lesen ebenso (laut Code-Kommentar). Auf einer Nutzlast, die ein Vielfaches von vier ist, wird eine Anzahl abgelehnt, die der Body nicht hält. Tests: `crates/wire-codec/src/decode.rs::padding_tests::padding_is_counted_only_where_it_can_be_present`, `crates/dcps/tests/contract_wire_codec.rs::xtypes_7_6_3_1_2_the_padding_count_ends_the_data_where_it_can_be_padding`, `crates/wire-probe/tests/vendor_bytes.rs::xtypes_7_4_3_5_3_a_reader_that_is_told_the_padding_count_stops_at_the_data`, `crates/dcps/src/runtime.rs::tests::xtypes_7_6_3_1_2_strip_user_encap_reads_an_unaligned_body_whose_count_exceeds_it`.

### 4.3 Datenrepräsentation

- Ein Writer serialisiert jedes Sample einmal, im ersten Element seiner Angebotsliste (`crates/rtps/src/publication_data.rs:75–94`). Ein Writer kann daher nicht gleichzeitig einen reinen XCDR1- und einen reinen XCDR2-Reader bedienen (laut Doku, `cross-vendor-validation.md`).
- Standard `[XCDR1]` (XTypes 1.3 §7.6.3.1.1; `[XCDR1, XCDR2]` ist Einstellung): passt zu Readern mit der DDS-Standardliste `[XCDR1]` (Cyclone- und Fast-DDS-`shape_main`, RTI-DataReader). Ein Reader, der nur XCDR2 annimmt (Cyclone `shape_main -x 2`), matcht nicht; Fall `N1` in `tools/dcps-shapes-interop.sh:249–255`.
- Eine Runtime aus der C-API (`zerodds_runtime_create*`) bietet `[XCDR2, XCDR1]` an, weil ihre Aufrufer XCDR2-Bytes übergeben (`ffi_data_representation_offer`, `crates/zerodds-c-ffi/src/lib.rs`). Ein Fast-DDS-3.6.1-Reader mit Standard-QoS sendet kein `PID_DATA_REPRESENTATION`, fordert also nur XCDR an, und matcht einen solchen Writer nicht (gemessen); XTypes 1.3 §7.6.3.1.1 verlangt von einem Reader ab Version 1.2, XCDR2 anzufordern. Abhilfe auf Fast-DDS-Seite: `representation()` um `XCDR2_DATA_REPRESENTATION` ergänzen (`tools/dispose-reader/fastdds/reader.cpp`).
- Pro Writer oder Reader: `DataWriterQos.data_representation`, `DataReaderQos.data_representation` (`Option<Vec<i16>>`, `crates/dcps/src/qos.rs:74`, `:235`).

### 4.4 Byte-Reihenfolge

Alle Vendoren schreiben auf x86 Little Endian. ZeroDDS liest Big Endian immer und schreibt es mit `wire.big_endian` (6.1.4). Gegenprobe laut Doku: Cyclone 59/59, Fast DDS 60/60, OpenDDS 40/40, RTI 60/60 dekodieren ZeroDDS-Big-Endian (`cross-vendor-validation.md`, „Big-endian axis“).

### 4.5 `long double`

DDS-XTypes 1.3 §7.4.1.1.1 Tabelle 31 macht FLOAT128 zu IEEE 754 binary128 (16 Oktette, Ausrichtung 8, unter XCDR2 4); so schreiben OpenDDS `master` (#5311) und Cyclone DDS 11.1.0 (laut Code-Kommentar, `crates/wire/src/long_double.rs`). OpenDDS bis 3.34 und Fast DDS (Fast CDR) auf x86-64 schreiben den x87-80-Bit-Extended-Wert in Oktett 0 bis 9 und sechs Fülloktette, bei gleicher Größe und Ausrichtung (laut Code-Kommentar). Der Strom zeigt die Form nicht; ein Leser der anderen Form liest einen anderen Wert ohne Fehler. ZeroDDS schreibt und liest binary128; `wire.long_double_format: x87` (6.1.9) stellt den Prozess auf die x87-Form um. Unter binary128 meldet die Laufzeit einen empfangenen Wert, dessen Oktette wie x87 aussehen, einmal je Prozess mit dem Ereignis `sample.long_double.x87_suspected` (Heuristik, `zerodds_wire::long_double::binary128_looks_like_x87`). Ein TypeObject bleibt binary128.

## 5 Security-Interop

Details in [security.md](security.md). Für den Anschluss an ein Fremdsystem gilt:

- Gleicher Identitäts-CA, gleiche Governance- und Permissions-Dokumente im OMG-Format; ZeroDDS lädt sie z. B. über `security.enclave_dir` (SROS2-Layout, `runtime.rs:2326–2340`).
- Handshake-Rolle: die kleinere GUID initiiert (Kommentar `crates/discovery/src/security/stack.rs:925–928`, gegen Cyclone geprüft).
- Automatisch und nicht abschaltbar: INFO_DST vor jedem gerichteten SEDP-Datagramm (`crates/discovery/src/sedp/writer.rs:565–597`) und vor jedem `VolatileSecure`-Datagramm, weil Cyclones gefilterter `VolatileSecure`-Reader auf die volle GUID matcht (`crates/discovery/src/security/volatile_secure.rs:91–94`).
- Gemessene Matrix (laut Doku, `docs/spec-coverage/cross-vendor-validation.md`, „DDS-Security, cross-vendor“): ZeroDDS↔Cyclone gesichert in beiden Richtungen; ZeroDDS↔OpenDDS für den reichen Typ; ZeroDDS↔Fast DDS nur mit RSA-Identitätszertifikaten; RTI nicht gemessen (Lizenz).
- projector #10376 („The gaps“): keine Zelle startet zwei gesicherte Participants aus einem Governance-/Permissions-Satz und prüft ein dekodiertes Sample.

## 6 Schalter, die das Wire an einen Peer anpassen

### 6.1 Laufzeit-Einstellungen

Ort: `zerodds.yaml`/`zerodds.d/`, Umgebung, `--set path=value`; Rangfolge Standard < Umgebung < Datei < Flag (`runtime.rs:3013–3024`). Ungültige Werte in einer Datei verhindern den Start mit Fundstelle (`runtime.rs:3521–3579`). Ungültige Werte nur in der Umgebung fallen auf den Standard zurück; für `wire.rtps_dialect` meldet die Laufzeit dann `config.rtps_dialect.unknown` auf dem Observability-Sink (`runtime.rs:5030–5074`, `:9446–9458`).

In Rust sind die Einstellungen Felder von `RuntimeConfig`. Ein Feld, dessen Wert ohne eigene Einstellung einem anderen Feld folgt, hält `None`, bis seine Einstellung oder das Programm es setzt, und wird dort aufgelöst, wo die Laufzeit es verwendet, durch die gleichnamige Methode: `minimal_type_flags_kept()`, `hash_id()`, `key_must_understand_declared()`, `component_hash_without_dheader()`, `component_dependents_as_members()` und mit ihnen `type_object_form()` folgen `codec_dialect`; `key_must_understand()` und `non_final_writers_offer_xcdr2()` folgen `codec_dialect` und `rtps_dialect`; `rtps_behaviour()` folgt `rtps_dialect`; `spdp_period()` folgt `participant_lease_duration`. Ein im Code gesetzter Dialekt, `RuntimeConfig { codec_dialect: Dialect::Cyclone, ..RuntimeConfig::from_standard_paths()? }`, ergibt deshalb dasselbe wie `wire.codec_dialect: cyclone`. Vor der Behebung von GitHub #79 löste der Loader diese Felder beim Laden auf, und dasselbe Struct-Update änderte nur die Nummerierung der Union-Zweige. Ein auf `Some(..)` gesetztes Feld hat Vorrang vor dem Dialekt. `data_representation_offer` wird beim Lesen der Einstellungen aufgelöst, weil `xtypes.beta` kein Feld ist; wo `wire.data_representation_offer` gesetzt ist, setzt der Loader außerdem `non_final_writers_offer_xcdr2: Some(false)`. Ein im Code gesetztes Angebot lässt das `[XCDR2]` des Dialekts für nicht-finale Writer bestehen. Test: `crates/dcps/tests/runtime_config_follows_dialect.rs`.

#### 6.1.1 `wire.data_representation_offer`

| | |
|---|---|
| Umgebung | `ZERODDS_DATA_REPR_OFFER` |
| Werte | `XCDR1`, `XCDR2`, als Kommaliste oder YAML-Liste, Reihenfolge bedeutsam |
| Standard | `XCDR1` (`DEFAULT_OFFER`, `publication_data.rs`) |
| Wirkung | Angebotsliste in SEDP; erstes Element = Format jedes Samples |
| Peer | `[XCDR2]` für Reader, die nur XCDR2 annehmen (Cyclone mit `-x 2`); Standard für RTI, Fast DDS, Cyclone-Standard, ROS 2 |
| Dialekt | Nicht gesetzt und `wire.rtps_dialect: cyclone` oder `wire.codec_dialect: cyclone`/`cyclone-11.0`/`ros-cyclone`: ein Writer eines `@appendable`- oder `@mutable`-Typs ohne eigene DataRepresentation bietet `[XCDR2]` an und schreibt XCDR2 (`RuntimeConfig::non_final_writers_offer_xcdr2()`, aufgelöst beim Anlegen des Writers, also folgt es auch einem im Code gesetzten Dialekt); ein Cyclone-11.0.1-Reader eines solchen Typs verlangt XCDR2. Gesetzt hat dieser Wert Vorrang vor dem Dialekt; ein im Code gesetztes Angebot (`RuntimeConfig::data_representation_offer`) nicht, `non_final_writers_offer_xcdr2: Some(false)` schon |
| XTypes 1.4 Beta | Nicht gesetzt und `xtypes.beta: true` (`ZERODDS_XTYPES_BETA`): Standard `[XCDR2]` für jeden Writer, auch `@final`, nach DDS-XTypes 1.4 Beta 1 (ptc/2026-02-06) §7.6.3.1.1 „Shall default to announce the XCDR2 representation identifier“ (GitHub #76); Test `crates/dcps/tests/writer_data_representation_dialect.rs`. Gesetzt hat dieser Wert Vorrang |
| Beleg | `tools/dcps-shapes-interop.sh` Fälle M1–M16 und N1; `crates/dcps/tests/sedp_data_representation_pid.rs`; Test `crates/dcps/tests/runtime_config_layering.rs:302–316` |
| Sonderfall | Die C-API setzt für `zerodds_runtime_create_ros_defaults` die ROS-Liste, wenn der Wert nicht gesetzt ist (`crates/zerodds-c-ffi/src/lib.rs:1087`) |

#### 6.1.2 `wire.data_representation_match`

| | |
|---|---|
| Umgebung | `ZERODDS_DATA_REPR_MATCH` |
| Werte | `strict` (XTypes 1.3 §7.6.3.1.1: die angebotene Repräsentation des Writers in der Reader-Liste), `tolerant` (irgendeine Überschneidung) |
| Standard | `strict`, die Klausel (`runtime.rs:4653–4658`; `DataRepMatchMode::default()`, `publication_data.rs:129`) |
| Wirkung | nur auf der Reader-Seite; auf der Writer-Seite entscheiden beide Modi gleich, weil der Writer nur sein erstes Element sendet (Kommentar `publication_data.rs:102–126`) |
| Peer | keiner gemessen; `tolerant` dient einem entfernten Writer, dessen erstes angebotenes Element in der Reader-Liste fehlt, während ein späteres darin steht |
| Beleg | `runtime_config_layering.rs:888` (`xtypes_7_6_3_4_1_the_xtypes_defaults_and_each_has_a_named_way_back`), `sedp_data_representation_pid.rs:387`; OMG `Test_DataRepresentation_0..3` mit `strict` gegen Connext, Cyclone, Fast DDS, beide Richtungen: 24/24 (Linux-Testhost) |

#### 6.1.3 `wire.rtps_dialect`

| | |
|---|---|
| Umgebung | `ZERODDS_RTPS_DIALECT` |
| Werte | `maximally-interoperable`, `cyclone`, `fastdds`, `opendds` (`crates/rtps/src/dialect.rs:425–516`) |
| Standard | `maximally-interoperable` |
| Wirkung | zwei Achsen: Form des SEDP-Dispose (`DisposeKeyForm`) und Ziel der SPDP-Antwort (`SpdpResponseTargets`); `cyclone`, `fastdds` und `opendds` setzen außerdem `xtypes.key_must_understand: implied`, wenn diese Einstellung nicht gesetzt ist (6.1.7), ebenso `wire.codec_dialect` mit denselben Namen und mit `cyclone-11.0`; `cyclone` lässt außerdem einen DataWriter eines `@appendable`- oder `@mutable`-Typs, dessen DataRepresentation weder am Writer noch am Topic gesetzt ist, `[XCDR2]` anbieten und XCDR2 schreiben, wenn `wire.data_representation_offer` nicht gesetzt ist (6.1.1), ebenso `wire.codec_dialect: cyclone`, `cyclone-11.0` oder `ros-cyclone` (`RuntimeConfig::non_final_writers_offer_xcdr2`; ein Reader von Cyclone DDS 11.0.1 verlangt für solche Typen XCDR2, gegen `[XCDR1]` kein Match, gemessen auf dem Linux-Testhost) |
| In Rust | `RuntimeConfig::rtps_dialect`; seine Tabelle (`RuntimeConfig::rtps_behaviour()`) wird bei der Verwendung aufgelöst, außer das Feld `rtps_behaviour` setzt eine (6.1) |
| Pro Peer | `DcpsRuntime::set_peer_rtps_dialect(prefix, dialect)`, `set_peer_rtps_behaviour(prefix, behaviour)` (`runtime.rs:11539–11570`); für alle Teilnehmer eines Herstellers `set_vendor_rtps_behaviour(vendor, behaviour)` (`runtime.rs:11597–11626`); nur per API |
| Beleg | `crates/rtps/tests/dialect_no_drift.rs`; `runtime_config_layering.rs:304`, `:435` |

| Wert | Dispose-Form | SPDP-Antwort | gemessene Version |
|---|---|---|---|
| `maximally-interoperable` | `K=1`, Key im Payload **und** `PID_KEY_HASH` | Locators + Absender | – |
| `cyclone` | `K=1`, Key im Payload, kein `PID_KEY_HASH` | nur Locators | Cyclone DDS 11.0.1 |
| `fastdds` | `K=0`, nur `PID_KEY_HASH` | nur Locators | Fast DDS 3.6.1 |
| `opendds` | wie Standard | Locators + Absender | OpenDDS 3.34.0 |

Der Standard wird von allen drei gemessenen Implementierungen angenommen (laut Code-Kommentar `dialect.rs`, `DisposeKeyForm::KeyInPayloadWithHash`). Einen Grund, den Wert gegenüber einem der drei Peers zu ändern, nennt der Code nicht; `cyclone`/`fastdds` reproduzieren deren eigene Form. Die dritte Achse `DirectedAddressing` ist für SEDP-Writer fest auf `PrefixEveryDatagram` (`sedp/writer.rs:555–563`). Fünf weitere Achsen betreffen nur User-Writer und hängen an keinem Dialektnamen: `GroupCoherentSetPid` (`writer.group_coherent_set_pid`), `HeartbeatGroupDigests` (`wire.omit_heartbeat_group_digests`), `GroupWireForm` (`writer.group_info_on_wire`), `EndOfSetForm` (nur per API; Satzende als GAP, für InterCOM 4.3.1) und `WriterGroupInfoWidth` (nur per API; `PID_WRITER_GROUP_INFO` mit 16 Oktetts, für Dust 0.17.0).

#### 6.1.4 `wire.big_endian`

| | |
|---|---|
| Umgebung | `ZERODDS_WIRE_BIG_ENDIAN` |
| Werte | `1`/`0` (in Dateien; Hilfetext nennt auch `true`/`false`, `runtime.rs:3819–3822`, `:3898–3901`) |
| Standard | `false` |
| Wirkung | Writer schreiben `*_BE`-Encapsulation und Big-Endian-Body |
| Peer | keiner verlangt es; Mess- und Interop-Schalter (`runtime.rs:2310–2313`) |
| Beleg | `crates/dcps/tests/shapes_type_idl_agreement.rs` (vier Modi); `cross-vendor-validation.md`, „Big-endian axis“ (laut Doku) |

#### 6.1.5 `xtypes.key_member_bounds`

| | |
|---|---|
| Umgebung | `ZERODDS_KEY_MEMBER_BOUNDS` |
| Werte | `enforced`, `ignored` (`crates/types/src/assignability.rs:228–252`) |
| Standard | `enforced` (Klausel) |
| Wirkung | Key-Member-Regeln aus XTypes 1.3 Tabelle 19 (Bound, Literale) beim Assignability-Check |
| Peer | `ignored` entspricht RTI 7.7.0, OpenDDS 3.35, CoreDX 6.15.3, HDDS 1.3.0 (alle vier `struct_key_*`-Paare matchen); `enforced` entspricht Cyclone 11.0.1 (verweigert drei von vier); gemessen 2026-09-13 in Selbstpaaren der OMG-Suite (laut Code-Kommentar `assignability.rs:207–227`) |
| Beleg | `crates/types/tests/table19_key_members.rs`; projector #10338 §C1 |

#### 6.1.6 `xtypes.type_consistency_absent`

| | |
|---|---|
| Umgebung | `ZERODDS_TYPE_CONSISTENCY_ABSENT` |
| Werte | `vendor`, `disallow`, `allow` (`crates/dcps/src/runtime.rs`, `AbsentTypeConsistency`) |
| Standard | `vendor` |
| Wirkung | ein entfernter Reader, dessen Ankündigung keine PID 0x0074 trägt (`SubscriptionBuiltinTopicData::type_consistency_announced` false), wird an der Policy gemessen, die diese Einstellung für seinen Participant nennt (`remote_reader_consistency`, `AbsentTypeConsistency::policy_for`). `vendor`: ALLOW_TYPE_COERCION mit den Standardwerten der Policy für einen Participant von OpenDDS (`0x0103`) und von Eclipse Cyclone DDS (`0x0110`) ohne Bit `0x40` in den `flags` seiner PID 0x8007 (3.2); DISALLOW_TYPE_COERCION, die Klausel von XTypes 1.3 §7.6.3.4.1, für jeden anderen und für einen unbekannten Participant (`VendorParticipantFlags::absent_type_consistency_kind`, `crates/rtps/src/vendor_participant_flags.rs`). `disallow`: die Klausel für jeden Peer. `allow`: ALLOW_TYPE_COERCION für jeden Peer. Ein Reader, der DISALLOW selbst ankündigt, behält es |
| Peer | OpenDDS (3.34.0 und `master`) schreibt die PID nur für einen Reader, dessen Policy vom Standard abweicht, und liest ihr Fehlen als ALLOW; Cyclone DDS bis 11.1.0 ebenso (laut Code-Kommentar, `ParameterListConverter.cpp` bzw. `ddsi_default_qos_reader`; Mitschnitte des DATA(r) von Cyclone 11.0.1 und `master`: der `dds-xtypes`-Client mit `--ignore-member-names f`, der `dds-rtps`-`shape_main` von `master`). Cyclone mit PR #2517 setzt Bit `0x40` und liest das Fehlen als DISALLOW. Fast DDS und RTI Connext schreiben die PID für jeden Reader (Mitschnitte in `crates/discovery/tests/fixtures/vendor-discovery/`). §7.6.3.4.1 Fußnote 8 verlangt, dass beide Seiten zum selben Schluss kommen; `vendor` liest die PID so wie der Peer. Verhaltensänderung gegenüber dem früheren Standard `disallow`: gegen OpenDDS und Cyclone 11.x gilt ein Reader ohne PID 0x0074 als ALLOW_TYPE_COERCION und wird nach Zuweisbarkeit statt nach Äquivalenz gematcht |
| Beleg | `crates/dcps/tests/type_consistency_absent_per_vendor.rs`; `crates/discovery/tests/type_consistency_vendor_flags.rs` (SPDP-Mitschnitte von OpenDDS 3.34.0, Cyclone DDS 11.0.1, Fast DDS und RTI Connext, Varianten mit gesetztem Bit); `crates/rtps/src/vendor_participant_flags.rs`, Test `xtypes_7_6_3_4_1_an_absent_policy_per_vendor`; `crates/dcps/tests/runtime_config_layering.rs::xtypes_7_6_3_4_1_the_xtypes_defaults_and_each_has_a_named_way_back`; `subscription_data.rs`, Test der entfernten PID 0x0074 |

#### 6.1.7 `xtypes.key_must_understand`

| | |
|---|---|
| Umgebung | `ZERODDS_KEY_MUST_UNDERSTAND` |
| Werte | `flagged`, `implied` (`crates/types/src/assignability.rs`, `KeyMustUnderstand`) |
| Standard | `flagged` (Klausel: DDS-XTypes 1.4 Beta 1 §7.3.3.4, 1.3 §7.2.2.4.4.4.8); ohne Einstellung `implied`, wenn `wire.rtps_dialect` `cyclone`, `fastdds` oder `opendds` nennt oder `wire.codec_dialect` `cyclone`, `cyclone-11.0`, `fastdds` oder `opendds` (`dialect_key_must_understand` in `crates/dcps/src/runtime.rs`, gelesen von `RuntimeConfig::key_must_understand()`, wo Typen verglichen werden); die gesetzte Einstellung hat Vorrang |
| Wirkung | wo zwei Typen auf MINIMAL-Äquivalenz verglichen werden (DISALLOW_TYPE_COERCION, starke Zuweisbarkeit), wird `IS_MUST_UNDERSTAND` eines Key-Members so verglichen, wie das TypeObject es trägt; `implied` nimmt es aus `IS_KEY`, in beiden Typen und in jedem Typ, den sie nennen. Die Zuweisbarkeit unter ALLOW_TYPE_COERCION vergleicht kein Member-Flag und ist unter beiden Werten gleich |
| Peer | `implied` für Cyclone DDS 11.0.1 und `master` mit Typbibliothek, für Fast DDS 3.6.1 mit der Typunterstützung von fastddsgen und für OpenDDS 3.35 mit der von opendds_idl: ein ZeroDDS-Writer matcht deren Reader nur damit (OMG `dds-rtps` `rtps-vendor-1` gegen `master`, Linux-Testhost: 15 von 15 rot ohne, 15 von 15 grün mit der Einstellung; die Reader von `tools/dispose-reader` ohne `@must_understand`: abgelehnt ohne, gematcht mit der Einstellung); die Wochengruppe `rtps-cyclone-master` setzt sie. Nicht nötig gegen Connext 7.7.0, CoreDX 6.15.3, Dust 0.16.1, HDDS 1.4.9 und InterCOM 4.3.1, deren Reader PID 0x0074 ankündigen (ihr OMG-`shape_main`), und gegen die Python-Bindung von Cyclone DDS, deren Reader sie ebenfalls ankündigt. Die Messungen stammen aus der Zeit vor `xtypes.type_consistency_absent: vendor`; unter diesem Standard gilt für einen Reader von OpenDDS oder Cyclone ohne PID 0x0074 und ohne Bit `0x40` ALLOW_TYPE_COERCION, dessen Zuweisbarkeit kein Member-Flag vergleicht (aus dem Code abgeleitet, nicht gemessen) |
| Beleg | `crates/types/tests/key_must_understand_cyclone.rs` (Cyclones `PID_TYPE_INFORMATION` und getTypes-Antwort aus dem Mitschnitt); `crates/dcps/tests/contract_types.rs`; `runtime.rs`, `a_vendor_dialect_brings_its_key_must_understand_reading_and_the_setting_wins` |
| Schreiben | wie das Bit in den eigenen TypeObjects von ZeroDDS geschrieben wird, regeln 6.1.13 und der Dialekt (6.3, „TypeObject-Formen“) |

#### 6.1.8 `xtypes.type_consistency_kind_encoding`

| | |
|---|---|
| Umgebung | `ZERODDS_TYPE_CONSISTENCY_KIND_ENCODING` |
| Werte | `specification`, `opendds-legacy` (`crates/types/src/qos.rs`, `TypeConsistencyKindEncoding`) |
| Standard | `specification` (Annex D: DISALLOW_TYPE_COERCION 0, ALLOW_TYPE_COERCION 1) |
| Wirkung | Nummerierung von `TypeConsistencyKind` in der PID 0x0074 der SEDP-Ankündigungen der eigenen Reader (`SedpStack::set_type_consistency_kind_encoding`); `opendds-legacy` schreibt den Wert plus eins (1 DISALLOW, 2 ALLOW). Die PID eines Peers wird unabhängig davon in der Nummerierung gelesen, die seine SPDP-Ankündigung nennt: ein OpenDDS-Participant ohne Bit `0x10` in `PID_OPENDDS_PARTICIPANT_FLAGS` (3.2) in der alten, jeder andere nach Annex D (`VendorParticipantFlags::type_consistency_kind_encoding`). Ein 12 Oktette langer Wert nach DDS-XTypes 1.4 Beta 1 §7.6.3.4.1 wird bis `force_type_validation` gelesen, die angehängten Member nicht |
| Peer | OpenDDS vor 3.35 nummeriert 1/2 (OpenDDS 3.34.0 kündigt `0xB005` = 3 an, ohne Bit `0x10`, Mitschnitt); OpenDDS 3.35 nummeriert nach Annex D, setzt das Bit und liest die alte Nummerierung von einem OpenDDS-Participant ohne das Bit, mit `UseLegacyTypeConsistencyKind` schreibt es die alte (laut Code-Kommentar). `opendds-legacy` nur für eine Installation, die allein mit OpenDDS vor 3.35 spricht: Cyclone DDS lehnt einen Wert über 1 ab (laut Code-Kommentar) |
| Beleg | `crates/dcps/tests/runtime_config_layering.rs::xtypes_7_6_3_4_3_the_type_consistency_kind_encoding_is_a_setting`; `crates/discovery/src/sedp/stack.rs`, Tests `xtypes_7_6_3_4_3_the_kind_of_an_opendds_participant_without_bit_0x10_is_read_as_before_3_35` und `a_lost_participant_takes_its_kind_numbering_with_it`; `crates/types/src/qos.rs`, Tests `opendds_legacy_numbering_reads_one_as_disallow_and_two_as_allow`, `opendds_legacy_numbering_writes_the_kind_plus_one`, `xtypes_1_4_beta_1_a_twelve_octet_policy_reads_its_first_seven` |

#### 6.1.9 `wire.long_double_format`

| | |
|---|---|
| Umgebung | `ZERODDS_LONG_DOUBLE_FORMAT` |
| Werte | `binary128`, `x87` (`crates/wire/src/long_double.rs`, `LongDoubleFormat`); ein unbekannter Wert wird abgelehnt, nicht durch den Standard ersetzt |
| Standard | `binary128` (DDS-XTypes 1.3 §7.4.1.1.1 Tabelle 31) |
| Wirkung | Form eines FLOAT128 im Nutzer-Sample, geschrieben und gelesen (4.5): `x87` ist der 80-Bit-Extended-Wert in Oktett 0 bis 9 und sechs Null-Oktette, in Big Endian die 16 Oktette als Ganzes umgekehrt. Ein Wert, den x87 nicht hält (mehr als 64 Bit Signifikand), wird gerundet und gezählt (`zerodds_wire::long_double_inexact_writes`). Unter `binary128` meldet ein empfangener Wert, der wie x87 aussieht, einmal je Prozess `sample.long_double.x87_suspected` (Stufe Warn). Ein TypeObject bleibt binary128. Prozessweit (`zerodds_wire::set_long_double_format`): die erste Runtime mit `x87` setzt die Form für die Rust-Writer und -Reader des ganzen Prozesses (generierter Rust-Code, reflektive Codecs); die Wire-Laufzeiten der anderen Sprachen unter `runtime/` haben keine solche Einstellung und schreiben binary128. Nicht an `wire.codec_dialect` gebunden: die Form folgt der CPU-Architektur des Peers, nicht seinem Vendor |
| Peer | `x87` für OpenDDS bis 3.34 und Fast DDS (Fast CDR) auf x86-64; der Standard für OpenDDS `master` (#5311) und Cyclone DDS 11.1.0 (laut Code-Kommentar) |
| Beleg | `crates/wire/tests/long_double.rs`, `crates/wire/tests/long_double_process.rs`, `crates/dcps/tests/long_double_format.rs`, `crates/wire-codec/tests/float128_json_hex.rs`; `crates/dcps/src/runtime.rs`, Tests `x87_octets_under_binary128_warn_once` und `under_x87_nothing_is_suspected` |

#### 6.1.10 Weitere Laufzeit-Hebel ohne Datei-Schlüssel

| Hebel | Ort | Zweck |
|---|---|---|
| `DataWriterQos.data_representation`, `DataReaderQos.data_representation` | `crates/dcps/src/qos.rs:74`, `:235` | Repräsentation pro Endpoint |
| `set_peer_rtps_dialect`, `set_peer_rtps_behaviour` | `runtime.rs:11548–11570` | RTPS-Dialekt pro Peer |
| `RuntimeConfig::ros_defaults()`, `multi_robot()` | `runtime.rs:4872–4922` | Profile |
| `RuntimeConfig { codec_dialect, rtps_dialect, .. }` | `crates/dcps/src/runtime.rs` | die Dialekte, im Code gesetzt; die Felder, die ihnen folgen, werden bei der Verwendung aufgelöst (6.1) |
| `delivery.mode` (`portable`, `raw-same-host`, `iceoryx`) | Einstellung, `runtime.rs:3876` | Same-Host-Pfad, `iceoryx` für Cyclone-iceoryx ([crates-bridges-services.md](crates-bridges-services.md)) |
| `DomainParticipant::set_minimal_type_object_camp` | `crates/dcps/src/participant.rs` | MINIMAL-Hash mit einem angehängten Oktett je Member (RTI Connext, CoreDX; projector #10338 §C2); keine Einstellung |
| `DomainParticipant::set_minimal_type_flags_kept` | `crates/dcps/src/participant.rs` | ändert `xtypes.minimal_type_flags` (6.1.11) für einen Participant nach dem Start; danach angelegte Topics nehmen den Wert in ihre Form (`DomainParticipant::type_object_form`) |

#### 6.1.11 `xtypes.minimal_type_flags`

| | |
|---|---|
| Umgebung | `ZERODDS_MINIMAL_TYPE_FLAGS` |
| Werte | `masked`, `kept` |
| Standard | `masked` (DDS-XTypes 1.3 Annex B, `TypeFlagMinimalMask`); ohne Einstellung `kept`, wenn `wire.codec_dialect` `cyclone` oder `cyclone-11.0` nennt (`Dialect::minimal_type_flags_kept`); die gesetzte Einstellung hat Vorrang |
| Wirkung | die Typ-Flags des MINIMAL-TypeObjects einer Struktur oder Union, das der Participant aus den registrierten COMPLETE-Objekten projiziert, in `PID_TYPE_INFORMATION` ankündigt und über TypeLookup ausliefert: `masked` behält nur die Erweiterbarkeit, `kept` auch `IS_NESTED` und `IS_AUTOID_HASH`. Die MINIMAL-Kennung eines Typs, der `@nested`, `@default_nested` oder `@autoid(HASH)` ist oder einen solchen nennt, unterscheidet sich zwischen beiden. Gesetzt beim Start des Participants (`RuntimeConfig::minimal_type_flags_kept()`: das Feld, wo es gesetzt ist, sonst der Wert des Codec-Dialekts); `DomainParticipant::set_minimal_type_flags_kept` ändert es danach, für die Projektion der Registry und für die Form der danach angelegten Topics (`DomainParticipant::type_object_form`; Test `crates/dcps/tests/runtime_config_follows_dialect.rs`, `github_79_set_minimal_type_flags_kept_moves_the_form_of_later_topics`) |
| Peer | `kept` für den `idlc` von Cyclone DDS 11.0.1 und 11.1.0 (`get_struct_flags`, `get_union_flags`, gelesen; die Korpusfälle mit diesen Annotationen in `tests/interop-corpus/cyclone*-type-objects.tsv`, gemessen). Cyclone DDS 11.1.0 lehnt einen Typ ab, dessen `@nested`-Membertypen ohne `IS_NESTED` angekündigt werden (der Typ aus GitHub #79, gemessen, siehe unten), und Cyclone DDS Insight arbeitet nur mit `kept` (#79, berichtet). RTI Connext 7.7.0, CoreDX 6.15.3 und HDDS 1.4.8 behalten `IS_AUTOID_HASH` ebenfalls (OMG-`struct_hashid_1`); keiner ihrer Dialekte wählt es |
| Beleg | `crates/types/tests/type_object_bridge.rs`; `crates/types/tests/typeobject_vendor_forms.rs`; `runtime.rs`, Tests `xtypes_annex_b_the_type_object_forms_follow_the_codec_dialect_and_each_setting_wins` und `xtypes_annex_b_the_started_runtime_projects_in_the_configured_minimal_form`; live: `tools/interop-live-peers`, Abschnitt `gh79` (projector #13870) |

#### 6.1.12 `xtypes.hash_id`

| | |
|---|---|
| Umgebung | `ZERODDS_HASH_ID` |
| Werte | `name`, `argument`, `omitted` (`zerodds_types::from_ast::HashIdForm`) |
| Standard | `name`; ohne Einstellung `argument`, wenn `wire.codec_dialect` `cyclone` oder `cyclone-11.0` nennt (`Dialect::hash_id_as_written`, aufgelöst von `RuntimeConfig::hash_id()`) |
| Wirkung | was ein COMPLETE-TypeObject in `AppliedBuiltinMemberAnnotations::hash_id` für einen Member mit `@hashid` schreibt: den Namen, aus dem die Member-ID gehasht wird (`name`), das Argument wie geschrieben und `""` für `@hashid` ohne Argument (`argument`), nichts (`omitted`). Die Member-ID ist unter allen dreien gleich. Die Einstellung ist die Form der TypeObjects, die ein Programm zur Laufzeit aus einem Modell bildet (`RuntimeConfig::type_object_form`; `zerodds_test_main --type-object-form configured`; die Typen aus `derive(DdsType)` und die eingebauten Typen, die ein Participant beim Anlegen eines Topics in seiner Form nimmt). Die TypeObjects generierten Codes entstehen beim Generieren, im Dialekt von `zerodds-idlc generate --dialect` oder `zerodds_build::Config::dialect` (6.3, „TypeObject-Formen“) |
| Peer | `argument` für den `idlc` von Cyclone DDS 11.0.1 und 11.1.0 (`get_builtin_member_ann`, gelesen; der Korpusfall `annotation-hashid-named` trägt `"alpha"` für `@hashid("alpha") long renamed` und `""` für `@hashid long beta` in den Dateien beider Versionen, gemessen); `omitted` für die OMG-dds-xtypes-Clients von RTI Connext 7.7.0, CoreDX 6.15.3, HDDS 1.4.8 und Cyclone DDS 11.0.1, der seine Typen zur Laufzeit baut und nicht mit `idlc` (ihre Hashes von `struct_hashid_2`). Unter `argument` nicht nachgebildet: `@hashid("x")` an einem Member namens `x`, das `idlc` als `"x"` schreibt und ZeroDDS als `""` (das Modell hält den gehashten Namen, nicht, ob ein Argument geschrieben war) |
| Beleg | `crates/types/tests/typeobject_vendor_forms.rs`, Tests `xtypes_annex_b_hash_id_is_the_name_the_argument_or_nothing` und `xtypes_annex_b_the_omitted_hash_id_gives_the_vendors_complete_hash`; `type_object_bridge.rs` |

#### 6.1.13 `xtypes.key_must_understand_written`

| | |
|---|---|
| Umgebung | `ZERODDS_KEY_MUST_UNDERSTAND_WRITTEN` |
| Werte | `always`, `declared` |
| Standard | `always` (DDS-XTypes 1.3 §7.2.2.4.4.4.8: Key-Member „shall always have their must understand attribute set to true“); ohne Einstellung `declared`, wenn `wire.codec_dialect` `cyclone` oder `cyclone-11.0` nennt (`Dialect::key_must_understand_declared`, aufgelöst von `RuntimeConfig::key_must_understand_declared()`) |
| Wirkung | ob ein Key-Member `IS_MUST_UNDERSTAND` (`0x10`) in einem TypeObject immer trägt oder nur, wo er selbst `@must_understand` ist. Das Flag steht im MINIMAL- und im COMPLETE-Objekt und verschiebt so beide Kennungen jedes Typs mit Key. Form der TypeObjects, die zur Laufzeit entstehen; generierter Code wie in 6.1.12. Wie das Flag im TypeObject eines Peers gelesen wird, regelt 6.1.7 |
| Peer | `declared` für den `idlc` von Cyclone DDS seit 11.0.0 (`get_struct_member_flags`: „Key and must-understand are independent member flags“, gelesen; `@key long` mit `0x21` in den Korpusdateien von 11.0.1 und 11.1.0, gemessen). Cyclone DDS 11.1.0 matcht einen Typ, der allein in diesem Flag von seinem abweicht, nach einem TypeLookup (gemessen, Abschnitt `gh79`, Läufe `api-flags`) |
| Beleg | `crates/types/tests/typeobject_vendor_forms.rs`, Test `xtypes_7_2_2_4_4_4_8_a_key_member_is_must_understand_unless_the_form_is_cyclones`; `type_object_bridge.rs`; `crates/zerodds-build/src/lib.rs`, Test `the_cyclone_dialect_writes_a_key_member_without_must_understand` |

#### 6.1.14 `xtypes.component_hash`

| | |
|---|---|
| Umgebung | `ZERODDS_COMPONENT_HASH` |
| Werte | `dheader`, `no-dheader` |
| Standard | `dheader` (§7.3.4.9.2 Schritt 4d, Regel (12) von §7.4.3.5.3); ohne Einstellung `no-dheader`, wenn `wire.codec_dialect` `cyclone` oder `cyclone-11.0` nennt (`Dialect::component_hash_without_dheader`, aufgelöst von `RuntimeConfig::component_hash_without_dheader()`) |
| Wirkung | der Hash einer stark zusammenhängenden Komponente über die `TypeObjectSeq` ihrer Member mit oder ohne deren `DHEADER` (6.3, „Rekursive Typen“). Form der TypeObjects, die zur Laufzeit entstehen; generierter Code wie in 6.1.12 |
| Peer | `no-dheader` für Cyclone DDS 11.1.0 (`idlc` und `libddsc`, das eine Komponente ablehnt, deren Hash es nicht selbst so rechnet; gemessen, Abschnitt `scc`, projector #13766) |
| Beleg | `type_object_bridge.rs`, Test `xtypes_7_3_4_9_2_the_recursive_corpus_types_are_cyclones_components`; `crates/dcps/tests/recursive_topic_type_wire.rs` |

#### 6.1.15 `xtypes.component_dependents`

| | |
|---|---|
| Umgebung | `ZERODDS_COMPONENT_DEPENDENTS` |
| Werte | `component`, `members` |
| Standard | `component` (§7.6.3.2.1: der `SCCIdentifier`); ohne Einstellung `members`, wenn `wire.codec_dialect` `cyclone` oder `cyclone-11.0` nennt (`Dialect::component_dependents_as_members`, aufgelöst von `RuntimeConfig::component_dependents_as_members()`) |
| Wirkung | was die `PID_TYPE_INFORMATION` eines Endpoints, dessen Typ in einer stark zusammenhängenden Komponente liegt, als Abhängigkeiten nennt: den `SCCIdentifier` der Komponente oder die übrigen Member, jedes mit seinem eigenen `scc_index` (6.3, „Rekursive Typen“; `RuntimeConfig::component_dependents_as_members()`). Die Ankündigung der Laufzeit selbst, auch für generierten Code |
| Peer | `members` für Cyclone DDS 11.1.0, das einen Typ für ungültig erklärt, dessen TypeInformation eine Komponente mit `scc_index` 0 nennt (gemessen, Abschnitt `scc`, projector #13766) |
| Beleg | `runtime.rs`, Tests `xtypes_7_6_3_2_1_the_cyclone_codec_dialects_name_a_components_other_members` und `xtypes_annex_b_the_type_object_forms_follow_the_codec_dialect_and_each_setting_wins`; `type_object_bridge.rs`, Test `xtypes_7_6_3_2_1_the_type_information_of_a_recursive_corpus_type_is_cyclones` |

### 6.2 `zerodds-idlc`

`tools/idlc/src/main.rs:1336–1390`. `--dialect <name>` und die Achsen-Flags `--<achse> <wert>` gelten nur für `generate` und wählen den CDR-Dialekt des erzeugten Codes (Abschnitt 6.3; `main.rs:601`, `:637`).

| Flag | Werte | Standard | Peer-Bezug |
|---|---|---|---|
| `--strict` | – | aus (`Dialect::ALL_VENDORS`) | lehnt jede Vendor-Erweiterung ab (`keylist`, `#pragma keylist`, `DCPS_*`); Portabilitätsprüfung |
| `--default-extensibility` | `final`, `appendable`, `mutable` | `appendable` | Cyclone-IDL ohne Annotation: `final` (Cyclone-Spalte `default-extensibility` = `final` in `docs/wire-axis-flags.md`) |
| `--encoding` | `xcdr1`, `xcdr2`, `pl-cdr1`, `pl-cdr2`, `delimited-cdr` | `xcdr2` | wählt die XCDR-Version des erzeugten Codecs; `xcdr2`, `delimited-cdr`, `pl-cdr2` erzeugen denselben Text (`main.rs:50–60`) |
| `--endian` / `--xcdr-endianness` | `le`/`be` bzw. `LE`/`BE` | `le` | ändert nur die Präambel; die Byte-Reihenfolge wählt der Writer (`main.rs:60–65`) |
| `--deny-warnings` | – | aus | Vendor-Warnungen als Fehler |
| `--dialect` | die Namen aus Abschnitt 6.3 | `specification` | nur `generate`: die Antworten eines Peers auf alle Wire-Achsen auf einmal, vor den Achsen-Flags (`main.rs:601`) |
| `--ros2` | – | aus | ROS-2-Dialekt: ein unqualifizierter Membertyp, der sich nur in der Groß-/Kleinschreibung vom Membernamen unterscheidet (`Pose pose;`), löst auf den Typ auf (`main.rs:431`) |

Der Parser-Dialekt (`zerodds_idl_parse::Dialect`) hat fünf boolesche Felder `rti`, `cyclone`, `fast_dds`, `open_dds`, `ros2` (`crates/idl-parse/src/dialect.rs:12–24`). `zerodds-idlc` kennt die zwei Stellungen `ALL_VENDORS` und `STRICT` (`--strict`) und setzt mit `--ros2` zusätzlich `ros2` (`tools/idlc/src/main.rs:188–198`); einzelne Vendoren lassen sich über die Kommandozeile nicht wählen.

### 6.3 CDR-Dialekt und Achsen

`zerodds_ast_layout::Dialect` (`crates/ast-layout/src/key.rs:4976`, `ALL` bei `:5141`): `specification` (Standard), `cyclone`, `cyclone-11.0`, `rti`, `fastdds`, `opendds`, `opensplice`, `ros-fastrtps`, `ros-cyclone`, `omniorb`, `tao`, `jacorb`, `hdds`. Ein unbekannter Wert ergibt `None` statt des Standards (`Dialect::parse`). `zerodds_dcps::runtime::CodecDialect` ist derselbe Typ, für das Feld `RuntimeConfig::codec_dialect` ohne Abhängigkeit von `zerodds-ast-layout`; ebenso `zerodds_dcps::runtime::RtpsDialect` für `rtps_dialect` (GitHub #79).

Unions: Member-IDs der Zweige ohne `@id` im TypeObject (XTypes 1.3 §7.2.2.4.4.3 und §7.3.1.2.1.1: der Diskriminator hat 0, die Zweige folgen ab 1) und das Must-understand-Flag am Diskriminator einer `@mutable`-Union (§7.2.2.4.4.4.6), je Dialekt (`Dialect::union_branches_from_zero`, `Dialect::mutable_union_branches_from_zero`, `Dialect::must_understand` in `crates/ast-layout/src/key.rs`; angewendet über `zerodds_types::from_ast::TypeObjectForm`):

| Dialekt | Zweige `@final`/`@appendable` | Zweige `@mutable` (TypeObject und Wire) | `must-understand` | Peer |
|---|---|---|---|---|
| `specification` | ab 1 | ab 1, `PID_SENTINEL` unter XCDR1 | `declared-key-and-discriminator` | Klausel; OpenDDS `master` nach PR #5300 (aus dem Quelltext, nicht gemessen, in keinem Release) |
| `cyclone` | ab 1 | ab 1, `PID_SENTINEL` unter XCDR1 und der Parameter jedes Members mit der Länge seines Werts (Rolle eines `@optional`-Members), unter XCDR2 jedes Member mit LC4 und NEXTINT (`nextint-members`) | `declared-and-discriminator` | Cyclone DDS 11.1.0 (aus dem Quelltext bei Tag `11.1.0`; Wire seit projector Arc 30 aufgezeichnet) |
| `cyclone-11.0` | ab 0 | ab 1 | `declared` | Cyclone DDS 11.0.x (gemessen 11.0.1; dessen `idlc` lehnt `@mutable`-Unions ab); die Nummerierung im TypeObject auch 11.1.0 mit `idlc -f legacy-union-member-ids`, dessen Oktette die von `cyclone` sind (Matrix-Spalte `cyclone-11.1-legacy-ids`: 1380 von 1380 Zellen gleich `cyclone-11.1`, `cyclone-11.0` schreibt 1344; projector #12951) |
| `ros-cyclone` | ab 0 | ab 1 | `declared` | ROS 2 liefert Cyclone DDS aus `releases/11.0.x`; eine ROS-Nachricht enthält keine Union |
| `opendds` | ab 0 | ab 0, ohne Sentinel (`branches-from-zero`) | `declared-and-key` | OpenDDS 3.34.0 (Wire gemessen, TypeObject laut Code-Kommentar) |
| übrige | ab 1 | ab 1 | siehe Achsentabelle | – |

Die Nummerierung der TypeObjects legen `zerodds-idlc generate --dialect` und `zerodds-build` (`Config::dialect`) fest; `wire.codec_dialect` und `wire.rtps_dialect` ändern sie nicht. Zwei Unions mit verschiedenen Zweig-IDs sind weder äquivalent noch zuweisbar (§7.6.3.4.2, §7.2.4.4.4.5). Der Korpus `tests/interop-corpus/cyclone-type-objects.tsv` ist mit `idlc` 11.1.0 erzeugt und trägt `# dialect: cyclone`, `tests/interop-corpus/cyclone-11.0-type-objects.tsv` mit demselben `idlc` unter `-f legacy-union-member-ids` und trägt `# dialect: cyclone-11.0` (Spalten `cyclone-11.1` und `cyclone-11.1-legacy-ids` von `zerodds-matrix`); `crates/types/tests/type_object_bridge.rs` prüft jede `cyclone*-type-objects.tsv` gegen den Dialekt ihrer Kopfzeile.

Rekursive Typen: der Hash einer stark zusammenhängenden Komponente (`TI_STRONGLY_CONNECTED_COMPONENT`, XTypes 1.3 §7.3.4.9.2) und die Abhängigkeiten, die die TypeInformation eines Typs in einer Komponente nennt (§7.6.3.2.1), je Dialekt (`Dialect::component_hash_without_dheader`, `Dialect::component_dependents_as_members`; angewendet über `TypeObjectForm::component_hash_without_dheader` und `TypeObjectForm::component_dependents_as_members`):

| Dialekt | Komponenten-Hash | Abhängigkeiten in der TypeInformation | Peer |
|---|---|---|---|
| `specification` und jeder nicht genannte Dialekt | MD5 über die `TypeObjectSeq` mit DHEADER (Schritt 4d, Regel (12) von §7.4.3.5.3) | der `SCCIdentifier` (`scc_index` 0) | Klausel |
| `cyclone`, `cyclone-11.0` | MD5 über Anzahl und Objekte, ohne DHEADER | die übrigen Member der Komponente, jedes mit eigenem `scc_index`; keine bei einer Komponente aus einem Typ | Cyclone DDS 11.1.0, mit und ohne `-f legacy-union-member-ids` (gemessen: die sieben rekursiven Korpusfälle der Matrix-Spalten `cyclone-11.1` und `cyclone-11.1-legacy-ids`, `type_object_bridge.rs`); `idlc` 11.0.1 übersetzt keinen rekursiven Typ |

Den Hash legen `zerodds-idlc generate --dialect` und `zerodds-build` fest, wie die Nummerierung der Union-Zweige; die TypeInformation bildet die Laufzeit, sie folgt `wire.codec_dialect` (`RuntimeConfig::component_dependents_as_members`). `zerodds_test_main` nimmt beides als `--component-hash` und `--component-dependents`. `libddsc` von Cyclone DDS 11.1.0 rechnet den Hash einer empfangenen Komponente nach und lehnt eine abweichende ab, und erklärt einen Typ für ungültig, dessen TypeInformation eine Komponente mit `scc_index` 0 nennt (`type_scc_verify_component_hash`, `type_add_deps`, gelesen bei Tag `11.1.0`).

TypeObject-Formen: wo der `idlc` von Cyclone DDS seine TypeObjects anders bildet als nach den Lesarten der Spezifikation, jeweils ein Feld von `zerodds_types::from_ast::TypeObjectForm`, das ein Dialekt beantwortet (`crates/ast-layout/src/key.rs`) und das eine Laufzeit-Einstellung hat (6.1.11 bis 6.1.15):

| Form | `specification` und jeder nicht genannte Dialekt | `cyclone`, `cyclone-11.0` | Festgelegt durch |
|---|---|---|---|
| Typ-Flags einer MINIMAL-Struktur oder -Union (`Dialect::minimal_type_flags_kept`) | `TypeFlagMinimalMask` (Annex B) | `IS_NESTED` und `IS_AUTOID_HASH` behalten | Generierung und die Projektion der Laufzeit (`xtypes.minimal_type_flags`) |
| `hash_id` eines Members mit `@hashid` (`Dialect::hash_id_as_written`) | der gehashte Name | das Argument wie geschrieben, `""` ohne Argument | Generierung (`xtypes.hash_id` für Objekte, die zur Laufzeit entstehen) |
| `IS_MUST_UNDERSTAND` eines Key-Members (`Dialect::key_must_understand_declared`) | immer (§7.2.2.4.4.4.8) | nur bei `@must_understand` | Generierung (`xtypes.key_must_understand_written`) |
| Hash einer stark zusammenhängenden Komponente (`Dialect::component_hash_without_dheader`) | mit `DHEADER` | ohne | Generierung (`xtypes.component_hash`) |
| Abhängigkeiten in der TypeInformation eines Komponentenmembers (`Dialect::component_dependents_as_members`) | `SCCIdentifier` | die übrigen Member | Laufzeit (`xtypes.component_dependents`) |

Die COMPLETE-Objekte generierten Codes entstehen beim Generieren; die MINIMAL-Objekte, die die Laufzeit ankündigt, projiziert sie daraus in ihrer Einstellung, und die TypeInformation bildet die Laufzeit. Ein Programm, das mit Cyclone DDS spricht, generiert seine Typen mit `zerodds-idlc generate --dialect cyclone` (oder `zerodds_build::Config::dialect(Dialect::Cyclone)`; `cyclone-11.0` gegen 11.0.x) und setzt `wire.codec_dialect: cyclone`: dann sind seine TypeObjects und Kennungen die von `idlc`. Typen, die in der Form der Spezifikation generiert sind und unter `wire.codec_dialect: cyclone` laufen, bekommen Cyclones MINIMAL-Typ-Flags und TypeInformation, behalten aber `IS_MUST_UNDERSTAND` an Key-Membern und den gehashten Namen in `hash_id`; die Kennungen eines Typs mit Key weichen dann von Cyclones ab. Gemessen gegen Cyclone DDS 11.1.0 mit dem Typ aus GitHub #79 (`@topic @final struct MyStruct { @key string id; AStruct a; BStruct b; }`, `AStruct` und `BStruct` `@final @nested`; `tools/interop-live-peers`, Abschnitt `gh79`, projector #13870), ZeroDDS allein über `wire.codec_dialect` eingestellt: unter `cyclone` sind beide Kennungen beider Seiten gleich (MINIMAL `ee1b8d0b35c030346299793b5c74`, COMPLETE `ae3d936ad855373e5f210716b4ce`), das Paar matcht und überträgt die Samples in beide Richtungen, auch wenn eine fehlende TCE als `disallow` gelesen wird; unter `specification` weichen die Kennungen ab (das Key-Flag, `IS_NESTED` der Membertypen), und in keiner Richtung kommt ein Sample an. Mit behaltenen MINIMAL-Typ-Flags und dem Key-Flag in der Form der Spezifikation (der Aufbau aus #79) weichen die Kennungen nur im Key-Flag ab, und beide Richtungen matchen nach einem TypeLookup. `type_object_bridge.rs` prüft die Korpustypen gegen die Kennungen und COMPLETE-Objekte von `idlc` unter dem Dialekt jeder Korpusdatei.

Die Typen aus `derive(DdsType)` und die eingebauten Typen aus Annex E (`DDS::String`, `DDS::KeyedString`, `DDS::Bytes`, `DDS::KeyedBytes`) bilden ihre TypeObjects zur Laufzeit, und ein Participant nimmt sie beim Anlegen eines Topics in seiner Form (`DomainParticipant::type_object_form`, das ist `RuntimeConfig::type_object_form` mit der MINIMAL-Projektion, die die Laufzeit hält und `set_minimal_type_flags_kept` und `set_minimal_type_object_camp` ändern; `DdsType::type_identifier_in`, `type_object_in`, `type_object_dependencies_in`, `type_component_in`, deren Vorgaben die Form generierten Codes behalten). Unter `wire.codec_dialect: cyclone` sind sie ohne Aufruf am Participant so gebildet, wie `zerodds-idlc generate --dialect cyclone` dieselbe IDL bildet. `DdsType::type_identifier()` und die übrigen Methoden ohne Form bleiben in der Form der Spezifikation. Gegen die Oktette von `idlc` 11.1.0 geprüft in `crates/codec/tests/gh88_type_objects.rs`: die Typen aus GitHub #88, eine Union mit zwei Struktur-Zweigen und die Korpusfälle `annotation-key-single` und `annotation-hashid-named` mit `derive(DdsType)` geschrieben. `SerializedTypeSupport` nimmt ebenfalls die Form des Participants: `create_type_support` bildet in der Form der Spezifikation, und `create_serialized_topic`, `create_dynamic_topic` und `register_type` bilden einen solchen Support in der Form des Participants neu (`SerializedTypeSupport::create_type_support_in`, `in_form`); ein in einer anderen Form gebildeter Support behält sie. Ein dynamischer Typ der C-API gibt seine TypeObjects in der Form eines Participants mit `zerodds_dyntype_type_object_in`, `zerodds_dyntype_dependency_count_in` und `zerodds_dyntype_dependency_in` aus (`crates/zerodds-c-ffi/src/dyntype_ffi.rs`); `zerodds_dyntype_type_object` und `zerodds_dyntype_dependency` bleiben in der Form der Spezifikation, und das C++-Binding (`DynTypeHandle`) übergibt diese an die C-API. Ein aus empfangenen TypeObjects wiederhergestellter Typ behält die empfangene Identität: seine COMPLETE-Objekte, solange sein Modell unverändert ist (`zerodds_types::from_ast::topic_type_objects_in`, `TypeObjectForm::as_recorded`; die Form der Spezifikation gab einem mit `0x21` empfangenen Schlüssel-Member die Flags `0x31`), und die mit ihm empfangenen MINIMAL-Objekte, wo sie übergeben werden (`SerializedTypeSupport::with_minimal_type_objects`), die der Participant anstelle seiner eigenen Projektion ankündigt. Tests: `crates/dcps/tests/type_support_form.rs`, `crates/zerodds-c-api/tests/dyntype_form.rs` (projector Arc 38, #14222).

Generierter Code nennt die Form seiner Kennung. `zerodds-build` schreibt `DdsType::TYPE_OBJECT_FORM` in jede `DdsType`-Implementierung, die eine `TYPE_IDENTIFIER` oder ein `type_object()` trägt: die Form seines `Config::dialect`, Feld für Feld. Für `derive(DdsType)`, die eingebauten Typen und eine handgeschriebene Implementierung, die nichts setzt, ist sie `None`: Ihre Kennung bildet ein Participant in seiner eigenen Form. `DomainParticipant::create_topic`, `create_topic_with_type_name` und `create_multitopic` vergleichen die Form, die ein Typ nennt, mit der des Participants (`DomainParticipant::type_object_form`) und zeichnen bei einem Unterschied das Ereignis `type.form.mismatch` (Warn) auf, mit den Attributen `topic`, `type`, `generated_form` und `participant_form`; eine Form steht darin, wie das `Display` von `TypeObjectForm` sie schreibt: die Einstellungen, die von der Spezifikation abweichen (unter `cyclone` `minimal_type_flags_kept, key_must_understand_declared, component_hash_without_dheader, component_dependents_as_members, hash_id=argument`), oder `specification`. Das Topic wird trotzdem angelegt: Ein Typ, der für einen anderen Dialekt als den des Participants generiert ist, kann gewollt sein, und eine Ablehnung hielte laufende Systeme an. Das ist der Aufbau aus GitHub #79, Typen in der Form der Spezifikation generiert an einem Participant unter `wire.codec_dialect: cyclone`. `zerodds-idlc generate --lang rust` schreibt eine `DdsType`-Implementierung nur für die Request- und Reply-Typen eines RPC-Service, ohne `TYPE_IDENTIFIER` und ohne Form. Die Zuordnung von Dialekt zu Form ist eine Funktion, `TypeObjectForm::of_dialect` (`crates/types/src/from_ast.rs`): `zerodds-idlc generate --dialect`, `zerodds-build` und `RuntimeConfig::type_object_form` nehmen sie, und die Laufzeit legt die `xtypes.*`-Einstellungen darüber (projector Arc 38, #13877). Tests: `xtypes_annex_b_a_type_in_another_form_is_reported_once_and_its_topic_created`, `xtypes_annex_b_a_type_in_the_participants_form_reports_no_form_mismatch` und `xtypes_annex_b_a_type_that_names_no_form_reports_no_form_mismatch` in `crates/dcps/src/runtime.rs`.

Ein Rust-`u8` ist in `derive(DdsType)` und `derive(WireRepr)` IDL `uint8` (`TK_UINT8`), als Feld, als Union-Zweig, als Diskriminator, als Element von `Vec<u8>`, `[u8; N]`, `&[u8]`, `Cow<[u8]>` und als Wert von `Option<u8>` (projector #14231). Ein Feld oder Zweig, dessen IDL beim Gegenüber `octet` (`TK_BYTE`) deklariert, etwa ein Puffer als `sequence<octet>`, wird `#[dds(idl = "octet")]` geschrieben; ein Typ aus `derive(WireRepr)` mit `#[wire(idl = "octet")]` ist `octet`; eine Union, deren IDL beim Gegenüber `switch (octet)` deklariert, wird `#[dds(discriminator = "u8", discriminator_idl = "octet")]` geschrieben (projector #14233; gegen die Kennungen von `idlc` 11.1.0 für den Korpusfall `union-discriminator-octet` geprüft in `crates/codec/tests/gh88_type_objects.rs`). `TK_BYTE` und `TK_UINT8` sind verschiedene Typen; sonst weichen beide Kennungen des Typs und jedes Typs, der ihn enthält, von denen des Gegenübers ab, und die beiden sind nicht zuweisbar. Die Oktette auf dem Wire sind für beide gleich. Bis #14231 war ein `u8` `octet`, und GitHub #88 war ein solcher Fall: seine Rust-Typen (`A(u8)`) deklarierten `octet a;`, wo seine IDL `uint8 a;` deklariert; die Kennungen von `idlc` 11.1.0 für die beiden IDL-Dateien weichen ab (MINIMAL `5f9a2ee09f8800362d906a823b42` gegen `423e247074180b9cb1b94648600b` für `MyStruct`), und der Rest des Typs (die `@final`-Enumeration mit `IS_DEFAULT_LITERAL` am ersten Literal, Diskriminator-Flags `0x0011`, Zweig-IDs ab 1, `IS_NESTED` der Union) ist so gebildet, wie `idlc` ihn bildet. Seit #14231 deklarieren die Rust-Typen des Issues ohne Attribut `uint8 a;`. Die eingebauten Typen (`DDS::Bytes`, `DDS::KeyedBytes`: `sequence<octet>`) und IDL-generierter Code folgen ihrer IDL und sind davon nicht berührt. Live gemessen gegen Cyclone DDS 11.1.0 auf dem Linux-Testrechner mit `tools/interop-live-peers`, Abschnitt `gh88`, unter `wire.codec_dialect: cyclone` (projector #14573, 13. Dezember 2026): die Rust-Typen des Issues ohne Attribut und die Union mit zwei Struktur-Zweigen haben die MINIMAL- und COMPLETE-Kennungen von `idlc`, matchen und tauschen in beiden Richtungen Samples aus; mit `#[dds(idl = "octet")]` gegen `uint8 a;` weichen die Kennungen ab, und die Endpoints matchen nicht.

Wireshark: tshark 4.6.5 liest den `PID_TYPE_INFORMATION` von Cyclone DDS 11.1.0 und von ZeroDDS gleichermaßen als fehlerhaft: Es erwartet vor einem `TypeIdentifierWithSize` keinen `DHEADER`, Annex B deklariert ihn `@appendable` (gemessen an den Mitschnitten des Abschnitts `gh79`; Wireshark 5.0.0 liest ihn, Commit `84d62967`, aus dem Quelltext). Beide Versionen lesen die Paare von `complete_to_minimal` einer getTypes-Antwort mit vier Oktetten zwischen den zwei Kennungen eines `TypeIdentifierPair`, das Annex B `@final` deklariert (gemessen mit 4.6.5 an einer Antwort in der Rahmung von ZeroDDS; ZeroDDS füllt die Liste für jede COMPLETE-Kennung, die es beantwortet, Cyclone DDS lässt sie leer). Eine getTypes-Antwort mit den TypeObjects einer Union mit zwei Struktur-Zweigen zerlegt 4.6.5 ohne Fehler, als ein DATA und aus DATA_FRAGs zusammengesetzt.

Wo erreichbar:

| Ort | Art |
|---|---|
| `zerodds-idlc generate` (`tools/idlc/src/main.rs:601`) | `--dialect` und die Achsen-Flags; der generierte Codec und die TypeSupport-Begleiter |
| `zerodds-build` (`crates/zerodds-build/src/lib.rs:283`, `:325`) | `Config::dialect`, `Config::axis` aus einem `build.rs` |
| `wireprobe-zerodds` (`crates/wire-probe/src/main.rs`) | `--dialect` und alle Achsen-Flags unten; Bytes schreiben (`--values`) oder lesen (`--in`) |
| `tools/wireprobe/wireprobe-zerodds-gen`, `-c-gen`, `-zig-gen` | `--dialect` und Achsen-Flags; Probe-Programme |
| `interop-results --dialects` (`tools/interop-results/src/dialect_fit.rs`) | sucht pro System die Achsenbelegung, die dessen aufgezeichnete Bytes reproduziert |
| `zerodds_lang_rules::generate::source(ast, language, key: LayoutKey)` (`crates/lang-rules/src/generate.rs:679`) | programmatisch: ein Aufrufer übergibt `LayoutKey::in_dialect(...)`; `zerodds-idlc` übergibt den mit `--dialect` gewählten Schlüssel |
| `crates/corba-interop/build.rs:328` | ORB-Dialekte für die CORBA-Brücke zur Build-Zeit |

Werte der Achsen-Flags (`wireprobe-zerodds --help`, `crates/wire-probe/src/main.rs`, Konstante `USAGE`):

| Flag | Werte | Wert von `specification` |
|---|---|---|
| `--length-codes` | `compact`, `universal-nextint` (Dialekte zusätzlich `reuse-nested-delimiter`, `short-where-it-fits`, `sized-or-nextint`) | `compact` |
| `--collection-delimiters` | `specification`, `enum-is-primitive`, `never` | `specification` |
| `--wstring-length` | `specification`, `character-count`, `character-count-terminated`, `specification-wide-units`, `ros-type-support` oder Koordinaten `octets\|characters/terminated\|unterminated/2\|4` | `specification` (Oktette, ohne Terminator, 2) |
| `--wchar-framing` | `fixed`, `giop-length-prefixed` | `fixed` |
| `--wchar-width` | `2`, `4` | `2` |
| `--map-delimiter` | `either-half`, `value-only` | `either-half` |
| `--wstring-units` | `stream`, `big-endian-always`, `byte-order-mark`, `host-unswapped` | `stream` |
| `--map-length` | `sequence-equivalent`, `rule-15-omits` | siehe `map_count_omitted_when_delimited` (`key.rs`) |
| `--fixed-digits` | `declared`, `value-precision`, `value-string-digits` | `declared` |
| `--enumerator-value` | `declared`, `ordinal` | `declared` |
| `--union-framing` | `specification`, `branches-from-zero`, `nextint-members` | `specification` |
| `--short-pid-range` | `up-to-reserved`, `all-fourteen-bits` | `up-to-reserved` |
| `--map-entries` | `declaration`, `ascending-key` | `declaration` |
| `--pl-cdr1-headers` | `specification`, `always-extended`, `short-true-length` | `specification` |
| `--pid-flags` | `sentinel-must-understand`, `bare`, `impl-extension-members` | `sentinel-must-understand` |
| `--enum-holder` | `declared`, `bit-bound-dropped` | `declared` |
| `--union-labels` | `sign-extended`, `negative-unmatched-below-32` | `sign-extended` |
| `--key-holder` | `forced-final`, `as-declared` | – |
| `--key-holder-order` | `ascending-member-id`, `declaration` | – |
| `--key-holder-alignment` | `aligned`, `data-encoding`, `packed` | `aligned` |
| `--default-extensibility` | `final`, `appendable`, `mutable` | `appendable` |
| `--defaulted-discriminator-member` | `type-default`, `stream-value` | `type-default` |
| `--element-padding` | `aligned`, `packed` | `aligned` |
| `--aggregate-delimiter` | `specification`, `never` | `specification` |
| `--sequence-element-delimiter` | `never`, `before-each-non-final-element` | `never` |
| `--wstring-code-units` | `utf16`, `utf8` | `utf16` |
| `hashed-id-counter` | kein Flag; `ComposeOptions::hashed_id_advances_the_counter` beim Lowering | „advances“ (`key.rs`, `hashed_id_advances_the_counter`) |

Vendorwerte der Achsen, auf denen sich DDS-Implementierungen unterscheiden (laut Doku, `docs/wire-axis-flags.md`, erzeugt von `interop-results --dialects`; Werte in Klammern dort = nicht durch eine Aufzeichnung festgelegt, hier weggelassen und durch „·“ ersetzt; hochgestellte Ziffer = XCDR-Version). Die Cyclone-Spalten sind die Aufzeichnung von Cyclone DDS 11.0.1, also `cyclone-11.0`; `cyclone` (11.1.0) weicht davon auf dem Wire nur mit dem Must-understand-Flag am Diskriminator einer `@mutable`-Union ab, die 11.0.1 ablehnt:

| Achse | Cyc¹ | Cyc² | RTI¹ | RTI² | FD¹ | FD² | ODDS¹ | ODDS² |
|---|---|---|---|---|---|---|---|---|
| `collection-delimiters` | · | specification | · | never | · | enum-is-primitive | · | specification |
| `default-extensibility` | · | final | · | appendable | · | appendable | · | appendable |
| `enum-holder` | declared | declared | · | · | bit-bound-dropped | bit-bound-dropped | bit-bound-dropped | bit-bound-dropped |
| `enumerator-value` | declared | declared | declared | declared | declared | declared | ordinal | ordinal |
| `hashed-id-counter` | advances | advances | skipped | skipped | advances | advances | skipped | skipped |
| `length-codes` | · | compact | · | reuse-nested-delimiter | · | short-where-it-fits | · | sized-or-nextint |
| `map-delimiter` | · | · | · | · | · | value-only | · | · |
| `map-entries` | · | · | · | · | ascending-key | ascending-key | ascending-key | ascending-key |
| `must-understand` | declared-and-discriminator | · | declared | declared | omitted | omitted | · | declared-and-key |
| `pid-flags` | sentinel-must-understand | · | sentinel-must-understand | · | bare | · | impl-extension-members | · |
| `pl-cdr1-headers` | always-extended | · | specification | · | short-true-length | · | short-true-length | · |
| `short-pid-range` | · | · | up-to-reserved | · | up-to-reserved | · | all-fourteen-bits | · |
| `union-framing` | specification | · | specification | specification | specification | specification | branches-from-zero | branches-from-zero |
| `union-labels` | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended |
| `wchar-width` | 2 | 2 | 4 | 2 | 2 | 2 | 2 | 2 |
| `wstring-counts` | octets | octets | characters | octets | characters | characters | octets | octets |
| `wstring-terminator` | unterminated | unterminated | terminated | unterminated | unterminated | unterminated | unterminated | unterminated |
| `wstring-unit` | 2 | 2 | 4 | 2 | 2 | 2 | 2 | 2 |
| `wstring-unit-order` | host-unswapped | host-unswapped | stream | stream | stream | stream | stream | stream |

Gate: `tools/interop-results/tests/dialect_completeness.rs` prüft, dass `--dialect <name>` allein jede aufgezeichnete Zeile des Systems reproduziert; Zeilenzahlen Cyclone 1148, RTI 1090, Fast DDS 1412, OpenDDS 1148, OpenSplice 191 (161 oktettgleich, 30 nur Padding), HDDS 326 (laut Doku, `0b2e8df9f6b:docs/wire-axes-followup.md`, „The gate“). Dieselbe Datei prüft die Leserichtung über `dialect_read_completeness.rs`. `hdds` ist wie jeder andere Dialekt **opt-in**: `--dialect hdds` und sonst nichts. Seine vier gemessenen Abweichungen von XTypes 1.3 sind gepackte Sammlungselemente (`ElementPadding::Packed`), jedes Aggregat als `@final` ohne DHEADER und ohne EMHEADER (`AggregateDelimiter::Never`), eine Vier-Oktett-Länge vor jedem Element einer `sequence`, deren Elementtyp nicht `@final` ist (`SequenceElementDelimiter::BeforeEachNonFinalElement`), und ein `wstring` in UTF-8 (`WstringCodeUnits::Utf8`). `systems.rs:144–175` hält fest, was die Spalte ist.

Folge für Anwendungen: Weicht ein Peer auf einer Achse von `specification` ab und kommt das Konstrukt im Typ vor, tauschen Anwendung und Peer andere Bytes aus. Es gibt dafür keine Laufzeit-Einstellung. Betroffene Konstrukte je Peer:

| Peer | Konstrukte mit abweichender Wire-Form |
|---|---|
| Cyclone | `wstring` (Einheiten in Host-Reihenfolge), negative Union-Labels mit Diskriminator < 32 Bit ohne `default:` (nur 11.0.x, Dialekt `cyclone-11.0`; 11.1.0 schreibt den Zweig), `@mutable` unter XCDR1 (immer erweiterter PL-Header), Extensibility ohne Annotation |
| RTI | `wstring`/`wchar` unter XCDR1 (Zeichen, Terminator, 4 Byte), Sequenz-Delimiter und Längencodes unter XCDR2 |
| Fast DDS | `wstring` (Zeichen), Enum mit `@bit_bound`, `map` (Reihenfolge, Delimiter), `@mutable` (PID-Flags, Must-Understand, kurze PL-Header), Sequenzen von Enums unter XCDR2 |
| OpenDDS | Enumeratoren mit `@value`, Enum mit `@bit_bound`, `map`, `@mutable` (PID-Flags, Längencodes), `@mutable union` |
| HDDS | `@appendable` und `@mutable` (als `@final` gerahmt, kein DHEADER/EMHEADER/Parameter-Header), Sammlungselemente gepackt, eine Länge vor jedem Element einer `sequence` eines nicht-`@final`-Typs, `wstring` als UTF-8, Big Endian (kein Encoder). Opt-in über `--dialect hdds` (`systems.rs:144–175`) |

### 6.4 Automatische Anpassungen ohne Schalter

| Verhalten | Auslöser | Belegstelle |
|---|---|---|
| Encapsulation-Header nach deklarierter Extensibility | jeder Writer | `crates/dcps/src/publisher.rs:3585–3603` (Anlass: OpenDDS `EncapsulationHeader::to_encoding`) |
| Key-only-ALIVE-DATA wird bestätigt und übersprungen | OpenDDS `register_instance` | `crates/rtps/src/reliable_reader.rs` (laut Doku, `cross-vendor-validation.md`) |
| PID-Flags `& 0x3FFF` beim PL_CDR1-Lesen | RTI `PID_EXTENDED` mit Must-Understand (`0x7F01`) | `crates/wire/src/reader.rs` (Maske `0x3FFF`); Tests `crates/wire/tests/vendor_reader.rs`, `crates/wire-probe/tests/pid_flag_positions.rs`. `cross-vendor-validation.md` nennt noch das entfernte `crates/cdr/src/xcdr1.rs` |
| `0x0083` und `0x800f` nebeneinander | jede Antwort mit Related Sample Identity | `runtime.rs:17939–17947` |
| INFO_DST vor SEDP und `VolatileSecure` | immer | `sedp/writer.rs:565–597`, `security/volatile_secure.rs:91–94` |
| Reader dekodiert XCDR1/XCDR2 und LE/BE nach Header | immer | `crates/dcps/src/subscriber.rs:56–79` |
| Füllbyte-Anzahl der Options nur abgezogen, wenn die Nutzlast ein Vielfaches von vier ist (4.2) | OpenDDS bis 3.34: Anzahl ohne Füllbytes | `crates/wire-codec/src/decode.rs::padding_present`, `crates/dcps/src/runtime.rs::user_encap_body` |
| TypeLookup-`instanceName` nach den ersten 24 Hexziffern, beliebige Schreibung und Entity-ID (4.1) | Fast DDS (`…000003c2`/`…000004c2`), Dust DDS (Präfix des Absenders), 24 Nullen | `crates/dcps/src/runtime.rs::type_lookup_request_addressee` |
| Nummerierung von `TypeConsistencyKind` in PID 0x0074 nach `0xB005` (3.2) | OpenDDS-Participant ohne Bit `0x10` | `crates/discovery/src/sedp/stack.rs` (`on_participant_discovered`) |

## 7 Gegenüber, Einstellungen, Beleg

| Gegenüber | nötige Einstellungen | Beleg |
|---|---|---|
| Cyclone DDS 11.0.1 | keine für Standardfälle. `wire.data_representation_offer: [XCDR2]` nur gegen Reader mit XCDR2-Liste (`-x 2`). IDL ohne Annotation mit `zerodds-idlc --default-extensibility final`. Typen mit Union: `zerodds-idlc --dialect cyclone-11.0` gegen 11.0.x, `cyclone` gegen 11.1.0 (6.3). TypeObjects und Kennungen wie die von `idlc`: mit diesem Dialekt generieren und `wire.codec_dialect` auf denselben setzen; Cyclone DDS Insight braucht mindestens die MINIMAL-Typ-Flags (6.1.11, GitHub #79). Konstrukte aus 6.3 meiden. Cyclone-Seite mit `Discovery/Tag`: denselben Wert in `discovery.domain_tag` | `crates/discovery/tests/cyclone_live_sedp.rs`; `crates/dcps/tests/cyclone_live_wlp.rs`; `crates/rtps/tests/cyclone_compliance.rs`; CI-Gate `tests/interop/ci/`; `tools/dcps-shapes-interop.sh` A/B, M-Fälle, N1 |
| Fast DDS 3.6.1 | keine für Standardfälle. Security nur mit RSA-Identitätszertifikaten (laut Doku). `long double` gegen Fast DDS auf x86-64: `wire.long_double_format: x87` (6.1.9). Konstrukte aus 6.3 meiden | `crates/discovery/tests/fastdds_live_spdp.rs`; die OMG-dds-rtps-Fälle von `rtps-vendor-1` (`tests/interop/omg/chunks.tsv`); CI-Gate `tests/interop/ci/`; `tools/dcps-shapes-interop.sh` C/D |
| RTI Connext 7.7.0 | ZeroDDS: keine. `xtypes.key_member_bounds: ignored`, wenn RTI-Writer breitere Keys senden sollen. RTI-Seite: `transport_builtin` = `UDPv4` auf demselben Host; Reader-Repräsentation um XCDR2 erweitern, wenn ZeroDDS XCDR2 schreibt; `NDDSHOME` gesetzt | `tools/dcps-shapes-interop.sh` E/F; `tests/interop/ci/rti/USER_QOS_PROFILES.xml` (Kommentar); `crates/rtps/src/publication_data.rs:1004–1043` (`0x8002`); `crates/discovery/src/type_lookup/server.rs:116–286` |
| OpenDDS 3.34.0 | ZeroDDS: `wire.data_representation_offer: [XCDR2]` gegen XCDR2-only-Reader; `wire.rtps_dialect` auf Standard oder `opendds` lassen (SPDP-Antwort an Absender). OpenDDS-Seite: `DCPSDefaultDiscovery` RTPS, `transport_type=rtps_udp`, `use_xtypes=no` gegen ZeroDDS-Writer ohne TypeObject. Typen mit Union: `zerodds-idlc --dialect opendds` (6.3). `long double` auf x86-64: `wire.long_double_format: x87` (6.1.9). Ein Reader ohne PID 0x0074 gilt unter dem Standard `xtypes.type_consistency_absent: vendor` als ALLOW_TYPE_COERCION (6.1.6). IDL: `DCPS_DATA_KEY` wird gelesen; ein Key-Pfad (`p.x`) macht `p` und `x` im inneren Typ zu Keys, ein Array-Element (`a[0]`) wird abgelehnt | `tools/dcps-shapes-interop.sh` G/H, M15/M16; `tests/perf/dds-roundtrip-bench/opendds_rtps.ini`; `crates/wire-probe/tests/opendds_mutable_framing.rs`; `crates/rtps/src/dialect.rs` (`SpdpResponseTargets`, 0/5 gegen 5/5) |
| OpenSplice CE 6.9 | nur XCDR1, beide Seiten mit `-x 1` gemessen. IDL: `#pragma keylist` wird gelesen wie von `idlpp` (im Modul, Komma, Pfad `a.b`); keine Struct-Vererbung, keine Annotationen auf OpenSplice-Seite. OpenSplice sendet `PID_KEY_HASH` ohne Padding zwischen Keys unterschiedlicher Breite (gemessen); `wire.codec_dialect: opensplice` lässt ZeroDDS ihn ebenso rechnen, Standard bleibt §7.6.8 | `tools/opensplice/README.md`; `tools/interop-results/src/systems.rs`; `crates/idl-lower/tests/keys_and_inheritance.rs` |
| HDDS (hddsgen 1.2.0) | nur Little Endian; die reflektiven Laufzeit-Codecs erreichen ihn opt-in über `wire.codec_dialect: hdds`. `zerodds-idlc generate --dialect hdds` erzeugt den Rust-Codec und alle zwanzig generierten Codecs, die alle drei Achsen tragen; jede Laufzeit prüft jede Achse gegen eine aufgezeichnete HDDS-Datei. Abgelehnt wird nur noch ein Aufruf ohne Ziel, mit `element-padding`, `sequence-element-delimiter` und `wstring-code-units` benannt (`zerodds_lang_rules::encode::axes_the_rust_codec_carries` / `axes_the_codecs_carry_for` / `axes_the_codecs_carry`, `crates/lang-rules/tests/hdds_axes_are_refused.rs`, `crates/lang-rules/tests/hdds_rust_codec.rs`; der erzeugte Rust-Code gegen die Bytes von HDDS: `tools/idlc/tests/dialect_byte_equality.rs::generated_rust_under_hdds_writes_and_reads_what_hdds_wrote`). RTPS-Laufzeitbetrieb nicht gemessen | `tools/interop-results/src/systems.rs:144–175`; `crates/wire-probe/tests/hdds_fill.rs`; `crates/wire-probe/tests/hdds_dialect.rs`; projector #10372 (laut Doku: 5 von 17 HDDS-Zellen oktettgleich mit ZeroDDS) |
| dust_dds 0.16.1 | `xtypes.key_member_bounds: ignored`: dust_dds kündigt den Key `color` von ShapeType unbeschränkt an, wo die IDL der Suite `string<128>` hat; nach XTypes 1.3 Tabelle 19 lehnt ein ZeroDDS-Reader den Writer sonst ab | `tools/omg-shape-main/src/main.rs` (`suite_settings`); `tools/omg-shape-main/README.md` |
| ROS 2 (`rmw_cyclonedds_cpp`, `rmw_fastrtps_cpp`) | über `rmw_zerodds_cpp` keine; `RuntimeConfig::ros_defaults` | [ros2.md](ros2.md); `crates/ros2-rmw/interop/run_multicast_free_xvendor.sh` |

## 8 Verfahren „Dialekt-Flags richtig setzen“

1. **Peer und Version feststellen.** `zerodds-admin discovery snapshot <domain>` zeigt die Participants mit ihrem SPDP-Inhalt (`tools/admin/src/main.rs:394`). Die Vendor-ID steht in `PID_VENDORID`. Versionen, die nicht in `tools/interop-results/src/systems.rs` stehen, sind nicht gemessen.
2. **Vendor-Seite auf Standard-Wire prüfen.** RTPS-Discovery, UDP statt Shared Memory, Standard-Ports, gleiche Domain-ID, keine Domain-Tags. Diese Punkte sehen auf ZeroDDS-Seite aus wie ein Interop-Fehler (`tools/dcps-shapes-interop.sh`, Kopfkommentar „Three configuration traps“).
3. **Typ vergleichen, bevor ein Flag gesetzt wird.** Beide Seiten aus derselben IDL generieren. Extensibility annotieren oder `--default-extensibility` wie der Peer setzen. Konstrukte aus der Tabelle in 6.3 für diesen Peer entfernen oder ersetzen. Mit `wireprobe-zerodds --dialect <peer>` lassen sich die Bytes, die der Peer erwartet, gegen `--dialect specification` vergleichen.
4. **Datenrepräsentation setzen.** Reader-Listen der Gegenseite ermitteln. Nimmt ein fremder Reader nur XCDR2 an: `wire.data_representation_offer: [XCDR2]`, sonst Standard lassen. Schreibt ein Writer eines Peers XCDR2 und ein anderer Reader verlangt XCDR1, diesen Writer pro Endpoint über `DataWriterQos.data_representation` trennen; ein Writer bedient nicht beide.
5. **Typprüfung abstimmen.** Wenn Endpoints trotz gleichem Typnamen nicht matchen: prüfen, ob der ZeroDDS-Endpoint ein TypeObject annonciert (C: `*_typed`), ob der Peer XTypes-Information verlangt (OpenDDS `use_xtypes`), und ob Key-Bounds abweichen (`xtypes.key_member_bounds`).
6. **RTPS-Dialekt nur mit Grund ändern.** `wire.rtps_dialect` auf dem Standard lassen, solange kein Peer die Dispose-Form oder die SPDP-Antwort ablehnt. Wird ein Wert gesetzt, in `zerodds.yaml` (Tippfehler verhindern den Start) statt in der Umgebung (Tippfehler fallen still auf den Standard zurück; Meldung nur auf dem Observability-Sink).
7. **Vendor-Sonderpfade einschalten, die ein Feature verlangt.** `wire.big_endian` nur für Messungen.
8. **Prüfen mit Sample-Zählung in beiden Richtungen.** Ein Match ist kein Nachweis; Maßstab ist die Zahl dekodierter Samples (projector #10376, „The five stages of a live proof“). Vorlage für einen Lauf: `tools/dcps-shapes-interop.sh`.
9. **Flag festhalten.** Jede vendorbezogene Einstellung als eigenes Drop-in (z. B. `zerodds.d/50-opendds.yaml`) ablegen, damit sie mit dem Peer wieder entfernt werden kann; `Config::origin_of` bzw. die Quellenangabe der Laufzeit nennt die Datei ([config.md](config.md)).

## 9 Offene und widersprüchliche Punkte

| Punkt | Stand |
|---|---|
| Anwendungsseitige CDR-Dialekte | Die dreizehn Layout-Dialekte (`zerodds_ast_layout::Dialect`) sind nur in `wireprobe-zerodds` wählbar; `zerodds-idlc` und die Laufzeit-Codecs erzeugen das Spec-Layout. `0b2e8df9f6b:docs/wire-axes-followup.md` („The dialect pass: a name that reaches the product“) beschreibt sie als Weg zum Produkt (D3). |
| `0x801c`-Anfrage an Cyclone | wirkt nicht: Cyclone liest herstellerspezifische PIDs nur mit der Tabelle der Sender-Vendor-ID (Eclipse/ADLINK, `ddsi_plist.c` 11.0.x); gemessen gegen Cyclone 11.0.1 0 von 167 DATA mit `PID_KEY_HASH` (D7). |
| GROUP-kohärente Sets gegen RTI | gemessen gegen Connext 7.7.0 (OMG `Test_CoherentSets_12`/`_21`, je 3 Läufe): `_21` OK, `_12` nicht. |
| OpenDDS-Reader-Repräsentationsliste | nur im Code-Kommentar genannt, nicht einzeln gemessen; M15/M16 zeigen nur, dass ZeroDDS den OpenDDS-Writer (XCDR2) liest. |
| OpenSplice | live `ShapeType` (OMG `dds-rtps`, `-x 1`) und die KeyHash-Spalte von `tools/keyhash-probe` (sechs Typen, `PID_KEY_HASH` vom Draht): ohne Padding zwischen Keys unterschiedlicher Breite, wie `KEYHASH_HAS_PADDING 0` im Quelltext; XTypes 1.3 §7.6.8 füllt auf. Achse `KeyHolderAlignment`, im Dialekt `opensplice` `packed` (D9). |
| KeyHash unter XCDR1 | Cyclone 11.0.1 und RTI 7.7.0 richten den Key-Holder unter XCDR1 bis 8 Byte aus (`@key short s; @key long long ll` → `0102 000000000000 0304…`), unter XCDR2 bis 4 wie §7.6.8; gemessen mit `tools/keyhash-probe`. RTI sendet ihn in `PID_KEY_HASH`. Die Dialekte `rti` und `cyclone` bilden das unter XCDR1 für generierten Code und `wireprobe-zerodds` ab (`data-encoding`); die Laufzeit rechnet den KeyHash stets über den kanonischen XCDR2-Holder, wie schon bei Reihenfolge und Verschachtelung. Der Wert `data-encoding` gibt für Cyclone den C-Kern bis 11.1.0 und cyclonedds-cxx `master` (PR #592) wieder; Cyclone C mit PR #2517 (offen) rechnet den KeyHash auch für XCDR1 über den PLAIN_CDR2-Holder wie §7.6.8, also `aligned`. Cyclone C bis 11.1.0 entscheidet zwischen Auffüllen und MD5 nach einer Höchstlänge, die die PL_CDR1-Parameterköpfe mitzählt (Cyclone-Issue #2498); das bildet ZeroDDS nicht nach (laut Code-Kommentar, `KeyHolderAlignment::DataEncoding` in `crates/ast-layout/src/key.rs`). Tests ohne Laufzeitänderung: `crates/wire-codec/tests/keyhash_xtypes_7_6_8_examples.rs`, `crates/wire-probe/tests/key_holder_alignment.rs`. |
| Cyclone-11.1.0-TypeObjects | Gemessen mit `idlc` 11.1.0 (`cyclone-type-objects.tsv`, Dialekt `cyclone`) und mit 11.1.0 unter `-f legacy-union-member-ids` (`cyclone-11.0-type-objects.tsv`, Dialekt `cyclone-11.0`), je 339 Fälle: unter dem Dialekt jeder Datei findet `type_object_bridge.rs` jeden Identifier gleich Cyclones und jedes COMPLETE-Objekt des Mappings eines Falls Oktett für Oktett; unter den Lesarten der Spezifikation weichen die Identifier an den drei Konstrukten aus 6.3, „TypeObject-Formen“ (ein `@key`-Member, `@hashid` ohne Argument, `@nested`/`@default_nested`/`@autoid(HASH)`) von Cyclones ab und nirgends sonst. Für die sieben rekursiven Fälle (`recursive-*`) schreibt `idlc` 11.1.0 Identifier einer stark zusammenhängenden Komponente (`TI_STRONGLY_CONNECTED_COMPONENT`, XTypes 1.3 §7.3.4.9.2), beide Tabellen führen sie samt `idlc`s TypeInformation. `idlc` lässt den DHEADER vor der Anzahl der `TypeObjectSeq` weg (Regel (12) von §7.4.3.5.3) und nennt in der TypeInformation die übrigen Member statt des `SCCIdentifier`. Unter den Dialekten `cyclone` und `cyclone-11.0` bildet ZeroDDS beides so (§6.3, „Rekursive Typen“), und `type_object_bridge.rs` vergleicht Komponenten und TypeInformation der sieben Fälle auf Gleichheit; der Standard bleibt die Spezifikation. Live gemessen gegen Cyclone DDS 11.1.0 mit `idlc`s Typunterstützung (`tools/interop-live-peers`, Abschnitt `scc`, projector #13766): in Cyclones Form Match und Samples in beiden Richtungen, in der Form der Spezifikation kein Datenfluss; Cyclone lehnt einen Komponenten-Hash ab, den es nicht selbst so rechnet, und einen Typ, dessen TypeInformation den `SCCIdentifier` nennt. |
| HDDS | Serialisierung mit Crate `hdds` 1.1.2/`hddsgen` 1.2.0, dds-xtypes-Suite mit `hdds-1.3.0_test_main`, dds-rtps-Suite mit `hdds-1.4.8_shape_main`. Die vier Abweichungen des generierten Serialisierers von XTypes 1.3 trägt `Dialect::Hdds`, opt-in; der Dialekt reproduziert alle 326 aufgezeichneten Zeilen. |
| QoS eines Writers oder Readers in Cyclone DDS Insight | Insight zeigt die QoS, die Cyclone für einen entfernten Writer oder Reader hält: was seine SEDP-Ankündigung trägt, und Cyclones Standard für eine fehlende Policy (11.1.0 `ddsi_handle_sedp_alive_endpoint`, aus dem Quelltext gelesen). HISTORY: ZeroDDS sendet `PID_HISTORY`, wenn sie nicht KEEP_LAST 1 ist (GitHub #87; `crates/dcps/tests/sedp_history_announcement.rs`); gegen Cyclone 11.1.0 gemessen: dessen DCPSPublication und DCPSSubscription halten KEEP_ALL für Writer und Reader eines KEEP_ALL-Topics (`tools/interop-live-peers/forms-check.sh run gh87`, projector #14578); Insight selbst nicht gemessen. RESOURCE_LIMITS: ZeroDDS sendet `PID_RESOURCE_LIMITS`, wenn ein Limit nicht LENGTH_UNLIMITED ist, Cyclone 11.1.0 liest ihn aus der Ankündigung eines Writers oder Readers (projector Arc 36; nicht live gemessen). RELIABILITY: `PID_RELIABILITY` trägt Art und `max_blocking_time`, wie die QoS des Writers oder Readers sie setzt (`UserWriterConfig::reliability`, `UserReaderConfig::reliability`; zuvor 100 ms unabhängig von der QoS); kein Matching vergleicht `max_blocking_time`. Cyclone verwirft eine ganze Ankündigung, deren RESOURCE_LIMITS ein Limit unter 1 außer LENGTH_UNLIMITED, `max_samples` unter `max_samples_per_instance` oder eine KEEP_LAST-Tiefe über `max_samples_per_instance` enthalten (`validate_resource_limits_qospolicy`, `final_validation_qos`, aus dem Quelltext gelesen). |

Behoben oder gemessen: `idlc --dialect` im Kommentar (`9629d14dc91`), die Vendor-ID-Ausnahmen im `dialect`-Modulkopf, die Standard-Writer-Repräsentation in `cross-vendor-validation.md`, `PID_DOMAIN_TAG` (gebaut, gegen Cyclone gemessen), `wire.data_representation_match: strict` (OMG `Test_DataRepresentation_0..3` gegen Connext, Cyclone, Fast DDS, beide Richtungen, 24/24), die Security-Aussage von projector #10376 (bezieht sich auf die Stufen der eigenen Kette), boolesche Laufzeitwerte (`true`/`false` werden zu `1`/`0` normalisiert, Test `every_boolean_setting_reads_true_and_false_as_the_digits`).
