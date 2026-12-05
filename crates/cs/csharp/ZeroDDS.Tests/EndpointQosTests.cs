// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// The `qos` argument of a DataWriter's and a DataReader's creation (DDS 1.4
// §2.2.2.4.1.5, §2.2.2.5.2.5) through the C# binding:
//
// - a QoS is taken as it is;
// - no QoS and DataWriterQosPlaceholder.Default / DataReaderQosPlaceholder.Default
//   (DATAWRITER_QOS_DEFAULT / DATAREADER_QOS_DEFAULT) are the default the
//   Publisher or Subscriber holds at the call; with the runtime setting
//   dcps.endpoint_qos_from_topic (env ZERODDS_ENDPOINT_QOS_FROM_TOPIC) that
//   default with the Topic QoS copied over it;
// - *.UseTopicQos (*_QOS_USE_TOPIC_QOS) is that default with the Topic QoS
//   copied over it, always; for a reader of a ContentFilteredTopic the
//   related Topic's.
//
// The C API resolves all three (crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs);
// the binding passes them on. Before, a Publisher or Subscriber with a
// PARTITION made the binding build `new DataWriterQos()` / `new DataReaderQos()`
// for an endpoint created without a QoS, which bypassed the Publisher's or
// Subscriber's default and the setting.
//
// The setting is read when a participant is created, from the standard paths
// and the process environment, which Environment.SetEnvironmentVariable does
// not change for native code; the test of it runs itself as a child
// (`dotnet test <this assembly> --filter`) once without the variable and once
// with it.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Text.RegularExpressions;
using Xunit;
using Xunit.Abstractions;
using ZeroDDS;
using ZeroDDS.Core;
using ZeroDDS.Domain;
using ZeroDDS.Pub;
using ZeroDDS.Qos;
using ZeroDDS.Sub;
using ZeroDDS.Topic;
using demo;
using DomainParticipantFactory = ZeroDDS.Domain.DomainParticipantFactory;

namespace ZeroDdsBindingTests;

public sealed class EndpointQosTests
{
    /// <summary>The setting's environment variable.</summary>
    private const string Setting = "ZERODDS_ENDPOINT_QOS_FROM_TOPIC";

    /// <summary>Set in a child run: <c>1</c> when the child expects the setting on, <c>0</c> off.</summary>
    private const string Child = "ZERODDS_CS_ENDPOINT_QOS_TEST_CHILD";

    private static readonly Duration ThreeSeconds = Duration.FromSeconds(3);
    private static readonly Duration FiveSeconds = Duration.FromSeconds(5);
    private static readonly Duration NineSeconds = Duration.FromSeconds(9);

    /// <summary>A writer of the fixture with the Topic QoS copied over the Publisher's default.</summary>
    private static readonly (Duration, Duration, DurabilityKind, int) WriterCombined =
        (ThreeSeconds, FiveSeconds, DurabilityKind.TransientLocal, 7);

    /// <summary>A reader of the fixture with the Topic QoS copied over the Subscriber's default.</summary>
    private static readonly (Duration, DurabilityKind, Duration) ReaderCombined =
        (ThreeSeconds, DurabilityKind.TransientLocal, NineSeconds);

    private readonly ITestOutputHelper _output;

    public EndpointQosTests(ITestOutputHelper output) => _output = output;

    /// <summary>The leased domain of the run.</summary>
    private static uint Domain()
    {
        string? leased = Environment.GetEnvironmentVariable("ZERODDS_TEST_DOMAINS");
        if (string.IsNullOrEmpty(leased))
        {
            throw new InvalidOperationException(
                "ZERODDS_TEST_DOMAINS is not set: run under tests/integration/with_domains.py");
        }
        return uint.Parse(leased.Split(',')[0]);
    }

    /// <summary>
    /// The Topic QoS of the tests: DEADLINE 3 s, LIFESPAN 5 s and DURABILITY
    /// TRANSIENT_LOCAL, policies a writer and a reader carry, away from their defaults.
    /// </summary>
    private static TopicQos TheTopicQos() => new()
    {
        Deadline = new DeadlinePolicy(ThreeSeconds),
        Lifespan = new LifespanPolicy(FiveSeconds),
        Durability = new DurabilityPolicy(DurabilityKind.TransientLocal),
    };

    /// <summary>A Publisher whose default DataWriter QoS has OWNERSHIP_STRENGTH 7, a policy a Topic does not carry.</summary>
    private static Publisher PublisherWithStrength7(DomainParticipant dp, PublisherQos? qos = null)
    {
        var pub = qos is null ? new Publisher(dp) : new Publisher(dp, qos);
        var d = pub.GetDefaultDataWriterQos();
        d.OwnershipStrength = new OwnershipStrengthPolicy(7);
        pub.SetDefaultDataWriterQos(d);
        Assert.Equal(7, pub.GetDefaultDataWriterQos().OwnershipStrength.Value);
        return pub;
    }

    /// <summary>
    /// A Subscriber whose default DataReader QoS has
    /// <c>autopurge_disposed_samples_delay</c> 9 s, a policy a Topic does not carry.
    /// </summary>
    private static Subscriber SubscriberWithDelay9(DomainParticipant dp, SubscriberQos? qos = null)
    {
        var sub = qos is null ? new Subscriber(dp) : new Subscriber(dp, qos);
        var d = sub.GetDefaultDataReaderQos();
        d.ReaderDataLifecycle = new ReaderDataLifecyclePolicy(
            d.ReaderDataLifecycle.AutopurgeNoWriterSamplesDelay, NineSeconds);
        sub.SetDefaultDataReaderQos(d);
        Assert.Equal(NineSeconds, sub.GetDefaultDataReaderQos().ReaderDataLifecycle.AutopurgeDisposedSamplesDelay);
        return sub;
    }

    /// <summary>DEADLINE, LIFESPAN, DURABILITY and OWNERSHIP_STRENGTH of a writer's QoS.</summary>
    private static (Duration, Duration, DurabilityKind, int) Policies(DataWriterQos q) =>
        (q.Deadline.Period, q.Lifespan.Duration, q.Durability.Kind, q.OwnershipStrength.Value);

    /// <summary>DEADLINE, DURABILITY and <c>autopurge_disposed_samples_delay</c> of a reader's QoS.</summary>
    private static (Duration, DurabilityKind, Duration) Policies(DataReaderQos q) =>
        (q.Deadline.Period, q.Durability.Kind, q.ReaderDataLifecycle.AutopurgeDisposedSamplesDelay);

    /// <summary>The default alone differs from the Topic QoS in each policy compared but the one a Topic does not carry.</summary>
    private static void AssertDefaultsDiffer(
        (Duration, Duration, DurabilityKind, int) writer, (Duration, DurabilityKind, Duration) reader)
    {
        Assert.Equal(7, writer.Item4);
        Assert.NotEqual(ThreeSeconds, writer.Item1);
        Assert.NotEqual(FiveSeconds, writer.Item2);
        Assert.NotEqual(DurabilityKind.TransientLocal, writer.Item3);
        Assert.NotEqual(ThreeSeconds, reader.Item1);
        Assert.NotEqual(DurabilityKind.TransientLocal, reader.Item2);
        Assert.Equal(NineSeconds, reader.Item3);
    }

    private static Topic<DemoTemp> TypedTopic(DomainParticipant dp, string name) =>
        new(dp, name, new DdsTopicTypeTraits<DemoTemp>(DemoTempTypeSupport.Instance), TheTopicQos());

    private static ContentFilteredTopic<byte[]> FilterReadingNoField(
        DomainParticipant dp, string name, Topic<byte[]> related) =>
        new(dp, name, related, "%0 = 'on'", new[] { "'on'" }, Array.Empty<CftField>());

    [Fact]
    public void dcps_2_2_2_4_1_5_use_topic_qos_copies_the_topic_qos_over_the_default_and_a_qos_is_taken_as_it_is()
    {
        using var dp = DomainParticipantFactory.CreateParticipant(Domain());
        using var topic = new Topic<byte[]>(dp, "EndpointQosUseTopic", new ByteSeqTraits(), TheTopicQos());
        using var pub = PublisherWithStrength7(dp);
        using var sub = SubscriberWithDelay9(dp);
        var dwDefault = pub.GetDefaultDataWriterQos();
        var drDefault = sub.GetDefaultDataReaderQos();
        AssertDefaultsDiffer(Policies(dwDefault), Policies(drDefault));

        using var wTopic = new DataWriter<byte[]>(pub, topic, DataWriterQosPlaceholder.UseTopicQos);
        using var wValue = new DataWriter<byte[]>(pub, topic, dwDefault);
        using var wNone = new DataWriter<byte[]>(pub, topic);
        using var wDefault = new DataWriter<byte[]>(pub, topic, DataWriterQosPlaceholder.Default);
        Assert.Equal(WriterCombined, Policies(wTopic.GetQos()));
        Assert.Equal(Policies(dwDefault), Policies(wValue.GetQos()));
        // No QoS and DATAWRITER_QOS_DEFAULT are one; what the setting makes of
        // them is the test of the setting.
        Assert.Equal(Policies(wNone.GetQos()), Policies(wDefault.GetQos()));

        using var rTopic = new DataReader<byte[]>(sub, topic, DataReaderQosPlaceholder.UseTopicQos);
        using var rValue = new DataReader<byte[]>(sub, topic, drDefault);
        using var rNone = new DataReader<byte[]>(sub, topic);
        using var rDefault = new DataReader<byte[]>(sub, topic, DataReaderQosPlaceholder.Default);
        Assert.Equal(ReaderCombined, Policies(rTopic.GetQos()));
        Assert.Equal(Policies(drDefault), Policies(rValue.GetQos()));
        Assert.Equal(Policies(rNone.GetQos()), Policies(rDefault.GetQos()));

        // The Topic QoS of a ContentFilteredTopic is its related Topic's.
        using var cft = FilterReadingNoField(dp, "EndpointQosUseTopicCft", topic);
        using var fTopic = new DataReader<byte[]>(sub, cft, DataReaderQosPlaceholder.UseTopicQos);
        using var fValue = new DataReader<byte[]>(sub, cft, drDefault);
        Assert.Equal(ReaderCombined, Policies(fTopic.GetQos()));
        Assert.Equal(Policies(drDefault), Policies(fValue.GetQos()));

        // The typed creates of a generated TypeSupport.
        using var typed = TypedTopic(dp, "EndpointQosUseTopicTyped");
        using var tw = new DataWriter<DemoTemp>(pub, typed, DataWriterQosPlaceholder.UseTopicQos);
        using var tr = new DataReader<DemoTemp>(sub, typed, DataReaderQosPlaceholder.UseTopicQos);
        Assert.Equal(WriterCombined, Policies(tw.GetQos()));
        Assert.Equal(ReaderCombined, Policies(tr.GetQos()));
    }

    /// <summary>
    /// PARTITION is the Publisher's and the Subscriber's (DDS 1.4 §2.2.3.13);
    /// the C API announces an endpoint whose QoS names none in theirs. The
    /// binding built <c>new DataWriterQos()</c> / <c>new DataReaderQos()</c>
    /// for an endpoint created without a QoS under a Publisher or Subscriber
    /// with a PARTITION: OWNERSHIP_STRENGTH 0 instead of the Publisher's 7,
    /// <c>autopurge_disposed_samples_delay</c> infinite instead of the
    /// Subscriber's 9 s. Neither policy is the Topic's, so the setting changes
    /// neither.
    /// </summary>
    [Fact]
    public void dcps_2_2_3_13_a_publishers_and_a_subscribers_partition_leave_their_endpoints_on_their_default_qos()
    {
        using var dp = DomainParticipantFactory.CreateParticipant(Domain());
        using var topic = new Topic<byte[]>(dp, "EndpointQosPartition", new ByteSeqTraits());
        using var pub = PublisherWithStrength7(dp,
            new PublisherQos { Partition = new PartitionPolicy { Names = { "P" } } });
        using var sub = SubscriberWithDelay9(dp,
            new SubscriberQos { Partition = new PartitionPolicy { Names = { "P" } } });
        using var w = new DataWriter<byte[]>(pub, topic);
        using var r = new DataReader<byte[]>(sub, topic);
        Assert.Equal(7, w.GetQos().OwnershipStrength.Value);
        Assert.Equal(NineSeconds, r.GetQos().ReaderDataLifecycle.AutopurgeDisposedSamplesDelay);
        // The partition still decides: the pair of partition P matches.
        w.WaitForMatched(1, Duration.FromSeconds(5));
        r.WaitForMatched(1, Duration.FromSeconds(5));
    }

    /// <summary>
    /// DDS 1.4 §2.2.2.4.1.15, §2.2.2.5.2.15: <c>set_default_*_qos</c> with
    /// <c>*_QOS_DEFAULT</c> goes back to the initial default, <c>set_qos</c>
    /// with it is the factory's default; <c>*_QOS_USE_TOPIC_QOS</c> belongs to
    /// the creation alone and is refused with BAD_PARAMETER.
    /// </summary>
    [Fact]
    public void dcps_2_2_2_4_1_15_the_placeholders_in_set_qos_and_set_default_qos()
    {
        using var dp = DomainParticipantFactory.CreateParticipant(Domain());
        using var topic = new Topic<byte[]>(dp, "EndpointQosPlaceholders", new ByteSeqTraits());
        using var pub = PublisherWithStrength7(dp);
        using var sub = SubscriberWithDelay9(dp);

        // Created with the default as a QoS value, so that set_qos with the
        // default changes no policy that is immutable once enabled.
        using var w = new DataWriter<byte[]>(pub, topic, pub.GetDefaultDataWriterQos());
        Assert.Throws<InvalidArgumentException>(() => w.SetQos(DataWriterQosPlaceholder.UseTopicQos));
        w.SetQos(DataWriterQosPlaceholder.Default);
        Assert.Equal(7, w.GetQos().OwnershipStrength.Value);
        Assert.Throws<InvalidArgumentException>(
            () => pub.SetDefaultDataWriterQos(DataWriterQosPlaceholder.UseTopicQos));
        pub.SetDefaultDataWriterQos(DataWriterQosPlaceholder.Default);
        Assert.Equal(0, pub.GetDefaultDataWriterQos().OwnershipStrength.Value);

        using var r = new DataReader<byte[]>(sub, topic, sub.GetDefaultDataReaderQos());
        Assert.Throws<InvalidArgumentException>(() => r.SetQos(DataReaderQosPlaceholder.UseTopicQos));
        r.SetQos(DataReaderQosPlaceholder.Default);
        Assert.Equal(NineSeconds, r.GetQos().ReaderDataLifecycle.AutopurgeDisposedSamplesDelay);
        Assert.Throws<InvalidArgumentException>(
            () => sub.SetDefaultDataReaderQos(DataReaderQosPlaceholder.UseTopicQos));
        sub.SetDefaultDataReaderQos(DataReaderQosPlaceholder.Default);
        Assert.NotEqual(NineSeconds,
            sub.GetDefaultDataReaderQos().ReaderDataLifecycle.AutopurgeDisposedSamplesDelay);
    }

    /// <summary>
    /// DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5 and <c>dcps.endpoint_qos_from_topic</c>:
    /// no QoS and <c>*_QOS_DEFAULT</c> are the default alone without the
    /// setting and the default with the Topic QoS over it with it, under a
    /// Publisher and a Subscriber with a PARTITION too; a QoS is taken as it
    /// is under both. A file of the standard paths overrides the environment;
    /// on a host where one names the setting the test says so and checks nothing.
    /// </summary>
    [Fact]
    public void dcps_2_2_2_4_1_5_no_qos_and_the_default_placeholder_follow_endpoint_qos_from_topic()
    {
        string? expected = Environment.GetEnvironmentVariable(Child);
        if (expected is not null)
        {
            Endpoints(expected == "1");
            return;
        }
        string? file = StandardPathsSetting();
        if (file is not null)
        {
            _output.WriteLine($"{file} names dcps.endpoint_qos_from_topic; {Setting} decides nothing here");
            return;
        }
        foreach (var (setting, expect) in new (string?, string)[] { (null, "0"), ("1", "1") })
        {
            RunChild(setting, expect);
        }
    }

    /// <summary>The checks of one child run; <paramref name="fromTopic"/> is what the setting is expected to be.</summary>
    private static void Endpoints(bool fromTopic)
    {
        using var dp = DomainParticipantFactory.CreateParticipant(Domain());
        using var topic = new Topic<byte[]>(dp, "EndpointQosFromTopic", new ByteSeqTraits(), TheTopicQos());
        using var pub = PublisherWithStrength7(dp);
        using var sub = SubscriberWithDelay9(dp);
        using var pubP = PublisherWithStrength7(dp,
            new PublisherQos { Partition = new PartitionPolicy { Names = { "P" } } });
        using var subP = SubscriberWithDelay9(dp,
            new SubscriberQos { Partition = new PartitionPolicy { Names = { "P" } } });
        var dwDefault = pub.GetDefaultDataWriterQos();
        var drDefault = sub.GetDefaultDataReaderQos();
        AssertDefaultsDiffer(Policies(dwDefault), Policies(drDefault));
        var w = fromTopic ? WriterCombined : Policies(dwDefault);
        var r = fromTopic ? ReaderCombined : Policies(drDefault);

        using var wNone = new DataWriter<byte[]>(pub, topic);
        using var wDefault = new DataWriter<byte[]>(pub, topic, DataWriterQosPlaceholder.Default);
        using var wNull = new DataWriter<byte[]>(pub, topic, (DataWriterQos?)null);
        using var wPartition = new DataWriter<byte[]>(pubP, topic);
        using var wValue = new DataWriter<byte[]>(pub, topic, dwDefault);
        Assert.Equal(w, Policies(wNone.GetQos()));
        Assert.Equal(w, Policies(wDefault.GetQos()));
        Assert.Equal(w, Policies(wNull.GetQos()));
        Assert.Equal(w, Policies(wPartition.GetQos()));
        Assert.Equal(Policies(dwDefault), Policies(wValue.GetQos()));

        using var rNone = new DataReader<byte[]>(sub, topic);
        using var rDefault = new DataReader<byte[]>(sub, topic, DataReaderQosPlaceholder.Default);
        using var rNull = new DataReader<byte[]>(sub, topic, (DataReaderQos?)null);
        using var rPartition = new DataReader<byte[]>(subP, topic);
        using var rValue = new DataReader<byte[]>(sub, topic, drDefault);
        Assert.Equal(r, Policies(rNone.GetQos()));
        Assert.Equal(r, Policies(rDefault.GetQos()));
        Assert.Equal(r, Policies(rNull.GetQos()));
        Assert.Equal(r, Policies(rPartition.GetQos()));
        Assert.Equal(Policies(drDefault), Policies(rValue.GetQos()));

        using var cft = FilterReadingNoField(dp, "EndpointQosFromTopicCft", topic);
        using var fNone = new DataReader<byte[]>(sub, cft);
        Assert.Equal(r, Policies(fNone.GetQos()));

        using var typed = TypedTopic(dp, "EndpointQosFromTopicTyped");
        using var tw = new DataWriter<DemoTemp>(pub, typed);
        using var tr = new DataReader<DemoTemp>(sub, typed);
        Assert.Equal(w, Policies(tw.GetQos()));
        Assert.Equal(r, Policies(tr.GetQos()));
    }

    /// <summary>
    /// Runs the setting test in a child <c>dotnet test</c> of this assembly with
    /// <see cref="Setting"/> set to <paramref name="setting"/> (null: unset).
    /// </summary>
    private static void RunChild(string? setting, string expected)
    {
        string test = typeof(EndpointQosTests).FullName + "."
            + nameof(dcps_2_2_2_4_1_5_no_qos_and_the_default_placeholder_follow_endpoint_qos_from_topic);
        var start = new ProcessStartInfo(DotnetHost())
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            UseShellExecute = false,
        };
        start.ArgumentList.Add("test");
        start.ArgumentList.Add(typeof(EndpointQosTests).Assembly.Location);
        start.ArgumentList.Add("--filter");
        start.ArgumentList.Add("FullyQualifiedName=" + test);
        start.Environment[Child] = expected;
        if (setting is null) start.Environment.Remove(Setting);
        else start.Environment[Setting] = setting;

        using var child = Process.Start(start)
            ?? throw new InvalidOperationException("dotnet test did not start");
        var stdout = child.StandardOutput.ReadToEndAsync();
        var stderr = child.StandardError.ReadToEndAsync();
        if (!child.WaitForExit(180_000))
        {
            child.Kill(entireProcessTree: true);
            Assert.Fail($"the child run with {Setting}={setting ?? "(unset)"} took longer than 180 s");
        }
        string output = stdout.Result;
        Assert.True(child.ExitCode == 0
                && Regex.IsMatch(output, @"Passed:\s+1\b") && Regex.IsMatch(output, @"Total:\s+1\b"),
            $"child run with {Setting}={setting ?? "(unset)"}: exit {child.ExitCode}\n{output}\n{stderr.Result}");
    }

    /// <summary>
    /// The <c>dotnet</c> host: the one the SDK names in DOTNET_HOST_PATH, else
    /// the one running this test host, else the one on PATH.
    /// </summary>
    private static string DotnetHost()
    {
        string? named = Environment.GetEnvironmentVariable("DOTNET_HOST_PATH");
        if (!string.IsNullOrEmpty(named) && File.Exists(named)) return named;
        string? self = Environment.ProcessPath;
        if (self is not null && Path.GetFileNameWithoutExtension(self) == "dotnet") return self;
        return "dotnet";
    }

    /// <summary>
    /// The file of the standard paths that names <c>endpoint_qos_from_topic</c>,
    /// or null. A file there overrides the environment, so the variable decides
    /// nothing. The paths are those of <c>zerodds_config::SystemLayout</c> for the
    /// stem <c>zerodds</c>, which <c>zerodds_dpf_create_participant</c> reads:
    /// <c>/etc/zerodds</c> and <c>/run/zerodds/zerodds.d</c> on Linux,
    /// <c>/usr/local/etc/zerodds</c> on macOS, <c>%PROGRAMDATA%\ZeroDDS</c> on
    /// Windows. The check is textual and does not follow includes.
    /// </summary>
    private static string? StandardPathsSetting()
    {
        string dir = OperatingSystem.IsWindows()
            ? Path.Combine(Environment.GetEnvironmentVariable("PROGRAMDATA") ?? @"C:\ProgramData", "ZeroDDS")
            : OperatingSystem.IsMacOS() ? "/usr/local/etc/zerodds" : "/etc/zerodds";
        var files = new List<string> { Path.Combine(dir, "zerodds.yaml") };
        var dropIns = new List<string> { Path.Combine(dir, "zerodds.d") };
        if (OperatingSystem.IsLinux()) dropIns.Add("/run/zerodds/zerodds.d");
        foreach (var dropIn in dropIns)
        {
            if (!Directory.Exists(dropIn)) continue;
            var names = new List<string>(Directory.EnumerateFiles(dropIn));
            names.Sort(StringComparer.Ordinal);
            files.AddRange(names);
        }
        foreach (var file in files)
        {
            try
            {
                if (File.Exists(file) && File.ReadAllText(file).Contains("endpoint_qos_from_topic"))
                    return file;
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
        return null;
    }
}
