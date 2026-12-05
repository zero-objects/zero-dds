// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// Qos.cs — public C# counterparts of the OMG DDS 1.4 §2.2.3 QoS policies
// and the 6 QoS sets (Spec §2.2.2.x.y get_qos/set_qos).
//
// API style: idiomatic C# with record structs for value-type
// policies and classes for QoS sets (mutable, builder-friendly).

using System;
using System.Collections.Generic;

namespace ZeroDDS.Qos;

// ======================================================================
// Enums
// ======================================================================

public enum ReliabilityKind : uint
{
    BestEffort = 1,
    Reliable = 2,
}

public enum DurabilityKind : uint
{
    Volatile = 0,
    TransientLocal = 1,
    Transient = 2,
    Persistent = 3,
}

public enum HistoryKind : uint
{
    KeepLast = 0,
    KeepAll = 1,
}

public enum OwnershipKind : uint
{
    Shared = 0,
    Exclusive = 1,
}

public enum LivelinessKind : uint
{
    Automatic = 0,
    ManualByParticipant = 1,
    ManualByTopic = 2,
}

public enum DestinationOrderKind : uint
{
    ByReceptionTimestamp = 0,
    BySourceTimestamp = 1,
}

public enum PresentationAccessScopeKind : uint
{
    Instance = 0,
    Topic = 1,
    Group = 2,
}

// ======================================================================
// Policy Records (Spec §2.2.3)
// ======================================================================

// The parameterless and the one-argument constructors give the defaults of
// DDS 1.4 §2.2.3 (the table of QoS policies). A `Core.Duration` parameter
// cannot default to anything but zero, and zero is the default of none of the
// durations below except LATENCY_BUDGET, TIME_BASED_FILTER and
// DURABILITY_SERVICE's cleanup delay: a reader that requested a DEADLINE of
// zero or a LIVELINESS lease of zero matched no writer with the defaults.

public sealed record class ReliabilityPolicy(ReliabilityKind Kind, Core.Duration MaxBlockingTime)
{
    /// <summary>DDS 1.4 §2.2.3.14: max_blocking_time 100 ms.</summary>
    public ReliabilityPolicy(ReliabilityKind kind = ReliabilityKind.Reliable)
        : this(kind, Core.Duration.FromMillis(100)) { }
}

public sealed record class DurabilityPolicy(DurabilityKind Kind = DurabilityKind.Volatile);

public sealed record class HistoryPolicy(
    HistoryKind Kind = HistoryKind.KeepLast,
    int Depth = 1);

public sealed record class DeadlinePolicy(Core.Duration Period)
{
    /// <summary>DDS 1.4 §2.2.3.7: an infinite period.</summary>
    public DeadlinePolicy() : this(Core.Duration.Infinite) { }
}

public sealed record class LatencyBudgetPolicy(Core.Duration Duration = default);

public sealed record class LifespanPolicy(Core.Duration Duration)
{
    /// <summary>DDS 1.4 §2.2.3.16: an infinite duration.</summary>
    public LifespanPolicy() : this(Core.Duration.Infinite) { }
}

public sealed record class TimeBasedFilterPolicy(Core.Duration MinimumSeparation = default);

public sealed record class LivelinessPolicy(LivelinessKind Kind, Core.Duration LeaseDuration)
{
    /// <summary>DDS 1.4 §2.2.3.11: AUTOMATIC with an infinite lease.</summary>
    public LivelinessPolicy(LivelinessKind kind = LivelinessKind.Automatic)
        : this(kind, Core.Duration.Infinite) { }
}

public sealed record class OwnershipPolicy(OwnershipKind Kind = OwnershipKind.Shared);

public sealed record class OwnershipStrengthPolicy(int Value = 0);

public sealed record class DestinationOrderPolicy(
    DestinationOrderKind Kind = DestinationOrderKind.ByReceptionTimestamp);

public sealed record class PresentationPolicy(
    PresentationAccessScopeKind AccessScope = PresentationAccessScopeKind.Instance,
    bool CoherentAccess = false,
    bool OrderedAccess = false);

/// <summary>DDS 1.4 §2.2.3.19: LENGTH_UNLIMITED (-1) for all three.</summary>
public sealed record class ResourceLimitsPolicy(
    int MaxSamples = -1,
    int MaxInstances = -1,
    int MaxSamplesPerInstance = -1);

public sealed record class TransportPriorityPolicy(int Value = 0);

public sealed record class EntityFactoryPolicy(bool AutoenableCreatedEntities = true);

public sealed record class WriterDataLifecyclePolicy(bool AutodisposeUnregisteredInstances = true);

public sealed record class ReaderDataLifecyclePolicy(
    Core.Duration AutopurgeNoWriterSamplesDelay,
    Core.Duration AutopurgeDisposedSamplesDelay)
{
    /// <summary>DDS 1.4 §2.2.3.22: both delays infinite.</summary>
    public ReaderDataLifecyclePolicy() : this(Core.Duration.Infinite, Core.Duration.Infinite) { }
}

public sealed record class DurabilityServicePolicy(
    Core.Duration ServiceCleanupDelay = default,
    HistoryKind HistoryKind = HistoryKind.KeepLast,
    int HistoryDepth = 1,
    int MaxSamples = -1,
    int MaxInstances = -1,
    int MaxSamplesPerInstance = -1);

public sealed class UserDataPolicy
{
    public byte[] Value { get; set; } = Array.Empty<byte>();
}

public sealed class TopicDataPolicy
{
    public byte[] Value { get; set; } = Array.Empty<byte>();
}

public sealed class GroupDataPolicy
{
    public byte[] Value { get; set; } = Array.Empty<byte>();
}

public sealed class PartitionPolicy
{
    public List<string> Names { get; set; } = new();
}

// ======================================================================
// QoS-Sets (Spec §2.2.3.3 .. §2.2.3.x)
// ======================================================================

public sealed class DomainParticipantFactoryQos
{
    public EntityFactoryPolicy EntityFactory { get; set; } = new();
}

public sealed class DomainParticipantQos
{
    public UserDataPolicy UserData { get; set; } = new();
    public EntityFactoryPolicy EntityFactory { get; set; } = new();
}

public sealed class TopicQos
{
    public DurabilityPolicy Durability { get; set; } = new();
    public DurabilityServicePolicy DurabilityService { get; set; } = new();
    public DeadlinePolicy Deadline { get; set; } = new();
    public LatencyBudgetPolicy LatencyBudget { get; set; } = new();
    public LivelinessPolicy Liveliness { get; set; } = new();
    public ReliabilityPolicy Reliability { get; set; } = new();
    public DestinationOrderPolicy DestinationOrder { get; set; } = new();
    public HistoryPolicy History { get; set; } = new();
    public ResourceLimitsPolicy ResourceLimits { get; set; } = new();
    public TransportPriorityPolicy TransportPriority { get; set; } = new();
    public LifespanPolicy Lifespan { get; set; } = new();
    public OwnershipPolicy Ownership { get; set; } = new();
    public TopicDataPolicy TopicData { get; set; } = new();
}

public sealed class PublisherQos
{
    public PresentationPolicy Presentation { get; set; } = new();
    public PartitionPolicy Partition { get; set; } = new();
    public GroupDataPolicy GroupData { get; set; } = new();
    public EntityFactoryPolicy EntityFactory { get; set; } = new();
}

public sealed class SubscriberQos
{
    public PresentationPolicy Presentation { get; set; } = new();
    public PartitionPolicy Partition { get; set; } = new();
    public GroupDataPolicy GroupData { get; set; } = new();
    public EntityFactoryPolicy EntityFactory { get; set; } = new();
}

public sealed class DataWriterQos
{
    public ReliabilityPolicy Reliability { get; set; } =
        new(ReliabilityKind.Reliable, Core.Duration.FromMillis(100));
    public DurabilityPolicy Durability { get; set; } = new();
    public DurabilityServicePolicy DurabilityService { get; set; } = new();
    public DeadlinePolicy Deadline { get; set; } = new();
    public LatencyBudgetPolicy LatencyBudget { get; set; } = new();
    public LivelinessPolicy Liveliness { get; set; } = new();
    public DestinationOrderPolicy DestinationOrder { get; set; } = new();
    public LifespanPolicy Lifespan { get; set; } = new();
    public OwnershipPolicy Ownership { get; set; } = new();
    public OwnershipStrengthPolicy OwnershipStrength { get; set; } = new();
    public PartitionPolicy Partition { get; set; } = new();
    public PresentationPolicy Presentation { get; set; } = new();
    public HistoryPolicy History { get; set; } = new();
    public ResourceLimitsPolicy ResourceLimits { get; set; } = new();
    public TransportPriorityPolicy TransportPriority { get; set; } = new();
    public WriterDataLifecyclePolicy WriterDataLifecycle { get; set; } = new();
    public UserDataPolicy UserData { get; set; } = new();
    public TopicDataPolicy TopicData { get; set; } = new();
    public GroupDataPolicy GroupData { get; set; } = new();
}

public sealed class DataReaderQos
{
    public ReliabilityPolicy Reliability { get; set; } =
        new(ReliabilityKind.BestEffort, Core.Duration.FromMillis(100));
    public DurabilityPolicy Durability { get; set; } = new();
    public DeadlinePolicy Deadline { get; set; } = new();
    public LatencyBudgetPolicy LatencyBudget { get; set; } = new();
    public LivelinessPolicy Liveliness { get; set; } = new();
    public DestinationOrderPolicy DestinationOrder { get; set; } = new();
    public OwnershipPolicy Ownership { get; set; } = new();
    public PartitionPolicy Partition { get; set; } = new();
    public PresentationPolicy Presentation { get; set; } = new();
    public HistoryPolicy History { get; set; } = new();
    public ResourceLimitsPolicy ResourceLimits { get; set; } = new();
    public TimeBasedFilterPolicy TimeBasedFilter { get; set; } = new();
    public ReaderDataLifecyclePolicy ReaderDataLifecycle { get; set; } = new();
    public UserDataPolicy UserData { get; set; } = new();
    public TopicDataPolicy TopicData { get; set; } = new();
    public GroupDataPolicy GroupData { get; set; } = new();
}

// ======================================================================
// The special values of an endpoint's `qos` argument (DDS 1.4 §2.3.3)
// ======================================================================

/// <summary>
/// DATAWRITER_QOS_DEFAULT and DATAWRITER_QOS_USE_TOPIC_QOS (DDS 1.4 §2.3.3):
/// the two values of a DataWriter's <c>qos</c> argument that name no QoS
/// (§2.2.2.4.1.5). <see cref="Default"/> gives the writer the default
/// DataWriter QoS its Publisher holds at the call, as a constructor without a
/// QoS does; with the runtime setting <c>dcps.endpoint_qos_from_topic</c>
/// (environment <c>ZERODDS_ENDPOINT_QOS_FROM_TOPIC</c>) that default with the
/// Topic QoS copied over it. <see cref="UseTopicQos"/> gives it that default
/// with the Topic QoS copied over it, whatever the setting says. A
/// <see cref="DataWriterQos"/> is taken as it is.
/// <c>Publisher.SetDefaultDataWriterQos</c> and <c>DataWriter.SetQos</c>
/// take <see cref="Default"/> for the initial default and the Publisher's
/// default and refuse <see cref="UseTopicQos"/>
/// (<see cref="Core.InvalidArgumentException"/>).
/// </summary>
public readonly record struct DataWriterQosPlaceholder
{
    private DataWriterQosPlaceholder(bool useTopicQos) => IsUseTopicQos = useTopicQos;

    /// <summary>DATAWRITER_QOS_DEFAULT; <c>default(DataWriterQosPlaceholder)</c> is the same.</summary>
    public static DataWriterQosPlaceholder Default => default;

    /// <summary>DATAWRITER_QOS_USE_TOPIC_QOS.</summary>
    public static DataWriterQosPlaceholder UseTopicQos => new(true);

    /// <summary>Whether this is DATAWRITER_QOS_USE_TOPIC_QOS.</summary>
    public bool IsUseTopicQos { get; }

    /// <summary>
    /// The address the C API names it by, <c>zerodds_datawriter_qos_default()</c>
    /// or <c>zerodds_datawriter_qos_use_topic_qos()</c>: compared there, never read.
    /// </summary>
    internal IntPtr Address => IsUseTopicQos
        ? ZeroDDS.Native.DataWriterQosUseTopicQos()
        : ZeroDDS.Native.DataWriterQosDefault();

    /// <summary>The DDS 1.4 §2.3.3 name.</summary>
    public override string ToString() =>
        IsUseTopicQos ? "DATAWRITER_QOS_USE_TOPIC_QOS" : "DATAWRITER_QOS_DEFAULT";
}

/// <summary>
/// DATAREADER_QOS_DEFAULT and DATAREADER_QOS_USE_TOPIC_QOS (DDS 1.4 §2.3.3),
/// the reader counterparts of <see cref="DataWriterQosPlaceholder"/>
/// (§2.2.2.5.2.5): <see cref="Default"/> is the default DataReader QoS the
/// Subscriber holds at the call, with <c>dcps.endpoint_qos_from_topic</c> that
/// default with the Topic QoS copied over it; <see cref="UseTopicQos"/> that
/// default with the Topic QoS copied over it, always. For a reader of a
/// ContentFilteredTopic the Topic QoS is that of its related Topic.
/// <c>Subscriber.SetDefaultDataReaderQos</c> and <c>DataReader.SetQos</c>
/// take <see cref="Default"/> for the initial default and the Subscriber's
/// default and refuse <see cref="UseTopicQos"/>
/// (<see cref="Core.InvalidArgumentException"/>).
/// </summary>
public readonly record struct DataReaderQosPlaceholder
{
    private DataReaderQosPlaceholder(bool useTopicQos) => IsUseTopicQos = useTopicQos;

    /// <summary>DATAREADER_QOS_DEFAULT; <c>default(DataReaderQosPlaceholder)</c> is the same.</summary>
    public static DataReaderQosPlaceholder Default => default;

    /// <summary>DATAREADER_QOS_USE_TOPIC_QOS.</summary>
    public static DataReaderQosPlaceholder UseTopicQos => new(true);

    /// <summary>Whether this is DATAREADER_QOS_USE_TOPIC_QOS.</summary>
    public bool IsUseTopicQos { get; }

    /// <summary>
    /// The address the C API names it by, <c>zerodds_datareader_qos_default()</c>
    /// or <c>zerodds_datareader_qos_use_topic_qos()</c>: compared there, never read.
    /// </summary>
    internal IntPtr Address => IsUseTopicQos
        ? ZeroDDS.Native.DataReaderQosUseTopicQos()
        : ZeroDDS.Native.DataReaderQosDefault();

    /// <summary>The DDS 1.4 §2.3.3 name.</summary>
    public override string ToString() =>
        IsUseTopicQos ? "DATAREADER_QOS_USE_TOPIC_QOS" : "DATAREADER_QOS_DEFAULT";
}
