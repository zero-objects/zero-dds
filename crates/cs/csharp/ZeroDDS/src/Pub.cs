// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// Pub.cs — DDS-PSM-Cxx 1.0 §7.5.14.

using System;
using System.Runtime.InteropServices;
using ZeroDDS.Core;
using ZeroDDS.Domain;
using ZeroDDS.Topic;

namespace ZeroDDS.Pub;

/// <summary>Publisher (Spec §7.5.14.1).</summary>
public sealed class Publisher : IDisposable
{
    private IntPtr _handle;
    private readonly IntPtr _participant;
    private bool _disposed;

    /// <summary>Constructs via a Participant.</summary>
    public Publisher(DomainParticipant dp)
    {
        _participant = dp.Handle;
        _handle = Native.DpCreatePublisher(_participant, IntPtr.Zero);
        if (_handle == IntPtr.Zero) throw new DdsError("Publisher::create failed");
    }

    /// <summary>
    /// Constructs with explicit QoS (Spec §2.2.2.2.1.6). Its PARTITION
    /// (§2.2.3.13) is the Publisher's: the C API announces a writer that names
    /// no partition of its own in the Publisher's partitions.
    /// </summary>
    public Publisher(DomainParticipant dp, ZeroDDS.Qos.PublisherQos qos)
    {
        _participant = dp.Handle;
        using var scope = new ZeroDDS.QosBridge.NativeQosScope();
        var native = ZeroDDS.QosBridge.QosBridge.ToNative(qos, scope);
        unsafe { _handle = Native.DpCreatePublisher(_participant, (IntPtr)(&native)); }
        if (_handle == IntPtr.Zero) throw new DdsError("Publisher::create with QoS failed");
    }

    /// <summary>Native handle.</summary>
    public IntPtr Handle => _handle;

    /// <summary>
    /// The default DataWriter QoS (Spec §2.2.2.4.1.16
    /// <c>get_default_datawriter_qos</c>): what a DataWriter created without a
    /// QoS or with <see cref="ZeroDDS.Qos.DataWriterQosPlaceholder.Default"/>
    /// starts from.
    /// </summary>
    public ZeroDDS.Qos.DataWriterQos GetDefaultDataWriterQos() =>
        ZeroDDS.QosBridge.QosBridge.ReadDataWriterQos(
            p => Native.PubGetDefaultDatawriterQos(_handle, p), "Publisher::GetDefaultDataWriterQos");

    /// <summary>
    /// Sets the default DataWriter QoS (Spec §2.2.2.4.1.15
    /// <c>set_default_datawriter_qos</c>); writers created afterwards without
    /// a QoS of their own start from it.
    /// </summary>
    public void SetDefaultDataWriterQos(ZeroDDS.Qos.DataWriterQos qos)
    {
        using var scope = new ZeroDDS.QosBridge.NativeQosScope();
        var native = ZeroDDS.QosBridge.QosBridge.ToNative(qos, scope);
        unsafe
        {
            StatusCheck.Check(Native.PubSetDefaultDatawriterQos(_handle, (IntPtr)(&native)),
                "Publisher::SetDefaultDataWriterQos");
        }
    }

    /// <summary>
    /// <see cref="ZeroDDS.Qos.DataWriterQosPlaceholder.Default"/> sets the
    /// default back to the initial DataWriter QoS (Spec §2.2.2.4.1.15);
    /// <see cref="ZeroDDS.Qos.DataWriterQosPlaceholder.UseTopicQos"/> names no
    /// QoS without a Topic and is refused (<see cref="InvalidArgumentException"/>).
    /// </summary>
    public void SetDefaultDataWriterQos(ZeroDDS.Qos.DataWriterQosPlaceholder qos) =>
        StatusCheck.Check(Native.PubSetDefaultDatawriterQos(_handle, qos.Address),
            "Publisher::SetDefaultDataWriterQos(" + qos + ")");

    /// <summary>Suspend.</summary>
    public void Suspend() =>
        StatusCheck.Check(Native.PubSuspendPublications(_handle), "Publisher::Suspend");
    /// <summary>Resume.</summary>
    public void Resume() =>
        StatusCheck.Check(Native.PubResumePublications(_handle), "Publisher::Resume");
    /// <summary>Wait for acknowledgments.</summary>
    public void WaitForAcks(Duration timeout) =>
        StatusCheck.Check(Native.PubWaitForAcks(_handle, timeout.TotalMilliseconds),
            "Publisher::WaitForAcks");

    public void Dispose()
    {
        if (_disposed) return;
        _disposed = true;
        if (_handle != IntPtr.Zero)
        {
            Native.DpDeletePublisher(_participant, _handle);
            _handle = IntPtr.Zero;
        }
        GC.SuppressFinalize(this);
    }
    ~Publisher() { Dispose(); }
}

/// <summary>DataWriter&lt;T&gt; (Spec §7.5.14.5).</summary>
public sealed class DataWriter<T> : IDisposable
{
    private IntPtr _handle;
    private readonly IntPtr _publisher;
    private readonly ITopicTraits<T> _traits;
    private bool _disposed;

    /// <summary>
    /// Constructs with no QoS: DATAWRITER_QOS_DEFAULT (Spec §2.2.2.4.1.5), as
    /// <see cref="DataWriter{T}(Publisher, Topic{T}, ZeroDDS.Qos.DataWriterQosPlaceholder)"/>
    /// with <see cref="ZeroDDS.Qos.DataWriterQosPlaceholder.Default"/>.
    /// </summary>
    public DataWriter(Publisher pub, Topic<T> topic)
        : this(pub, topic, ZeroDDS.Qos.DataWriterQosPlaceholder.Default) { }

    /// <summary>
    /// Constructs with explicit QoS (Spec §2.2.2.4.1.5), taken as it is; null
    /// is DATAWRITER_QOS_DEFAULT. A QoS that names no PARTITION leaves the
    /// writer in the Publisher's partitions (§2.2.3.13), which the C API
    /// applies.
    /// </summary>
    public DataWriter(Publisher pub, Topic<T> topic, ZeroDDS.Qos.DataWriterQos? qos)
    {
        _publisher = pub.Handle;
        if (qos is null)
        {
            _handle = CreateHandle(_publisher, topic, ZeroDDS.Qos.DataWriterQosPlaceholder.Default.Address);
        }
        else
        {
            using var scope = new ZeroDDS.QosBridge.NativeQosScope();
            var native = ZeroDDS.QosBridge.QosBridge.ToNative(qos, scope);
            unsafe { _handle = CreateHandle(_publisher, topic, (IntPtr)(&native)); }
        }
        if (_handle == IntPtr.Zero) throw new DdsError("DataWriter::create with QoS failed");
        _traits = topic.Traits;
    }

    /// <summary>
    /// Constructs with DATAWRITER_QOS_DEFAULT or DATAWRITER_QOS_USE_TOPIC_QOS
    /// (Spec §2.2.2.4.1.5, see <see cref="ZeroDDS.Qos.DataWriterQosPlaceholder"/>):
    /// the default DataWriter QoS the Publisher holds now, with the Topic QoS
    /// copied over it for USE_TOPIC_QOS (and for DEFAULT under the runtime
    /// setting <c>dcps.endpoint_qos_from_topic</c>). The C API resolves both.
    /// </summary>
    public DataWriter(Publisher pub, Topic<T> topic, ZeroDDS.Qos.DataWriterQosPlaceholder qos)
    {
        _publisher = pub.Handle;
        _handle = CreateHandle(_publisher, topic, qos.Address);
        if (_handle == IntPtr.Zero) throw new DdsError("DataWriter::create with " + qos + " failed");
        _traits = topic.Traits;
    }

    /// <summary>
    /// F-TYPES-3 / #24: creates the native writer, using the typed create
    /// (<c>zerodds_pub_create_datawriter_typed</c>) when the topic's TypeSupport
    /// carries a serialized COMPLETE TypeObject — so the endpoint advertises the
    /// cross-binding <c>TypeIdentifier</c> before it is published (no None-window
    /// against discovery). A raw-byte / union / unlowerable type has an empty
    /// TypeObject and falls back to the byte-oriented create.
    /// </summary>
    private static IntPtr CreateHandle(IntPtr publisher, Topic<T> topic, IntPtr qos)
    {
        var typeObject = topic.Traits.TypeObject;
        if (topic.Traits is IGeneratedDdsWireTraits generated && generated.HasGeneratedWireSupport)
        {
            if (typeObject is not { Length: > 0 })
                throw new InvalidOperationException("Generated typed DDS support requires a nonempty CompleteTypeObject.");
            // Validate before entering the ABI. An old native library lacking
            // this entry point fails explicitly rather than using wrong framing.
            int representation = generated.NativeRepresentation;
            int extensibility = generated.NativeExtensibility;
            unsafe
            {
                fixed (byte* p = typeObject)
                {
                    return Native.PubCreateDatawriterTypedWire(publisher, topic.Handle, qos,
                        (IntPtr)p, (UIntPtr)typeObject.Length, generated.IsKeyed ? 1 : 0,
                        extensibility, representation);
                }
            }
        }
        if (typeObject is { Length: > 0 })
        {
            unsafe
            {
                fixed (byte* p = typeObject)
                {
                    return Native.PubCreateDatawriterTyped(publisher, topic.Handle, qos,
                        (IntPtr)p, (UIntPtr)typeObject.Length);
                }
            }
        }
        return Native.PubCreateDatawriter(publisher, topic.Handle, qos);
    }

    /// <summary>Native handle.</summary>
    public IntPtr Handle => _handle;

    /// <summary>The QoS the writer has (Spec §2.2.2.1.1.2 <c>get_qos</c>).</summary>
    public ZeroDDS.Qos.DataWriterQos GetQos() =>
        ZeroDDS.QosBridge.QosBridge.ReadDataWriterQos(
            p => Native.DwGetQos(_handle, p), "DataWriter::GetQos");

    /// <summary>
    /// Sets the writer's QoS (Spec §2.2.2.1.1.1 <c>set_qos</c>); a policy that
    /// is immutable once the writer is enabled raises
    /// <see cref="ImmutablePolicyException"/> when it changes.
    /// </summary>
    public void SetQos(ZeroDDS.Qos.DataWriterQos qos)
    {
        using var scope = new ZeroDDS.QosBridge.NativeQosScope();
        var native = ZeroDDS.QosBridge.QosBridge.ToNative(qos, scope);
        unsafe
        {
            StatusCheck.Check(Native.DwSetQos(_handle, (IntPtr)(&native)), "DataWriter::SetQos");
        }
    }

    /// <summary>
    /// <see cref="ZeroDDS.Qos.DataWriterQosPlaceholder.Default"/> sets the
    /// Publisher's default DataWriter QoS; USE_TOPIC_QOS belongs to the
    /// creation alone and is refused (<see cref="InvalidArgumentException"/>).
    /// </summary>
    public void SetQos(ZeroDDS.Qos.DataWriterQosPlaceholder qos) =>
        StatusCheck.Check(Native.DwSetQos(_handle, qos.Address), "DataWriter::SetQos(" + qos + ")");

    /// <summary>Writes a sample instance.</summary>
    public void Write(T sample)
    {
        var bytes = _traits.Encode(sample);
        var key = _traits is ZeroDDS.IGeneratedDdsWireTraits { HasGeneratedWireSupport: true, IsKeyed: true }
            ? KeyHash(sample) ?? throw new InvalidOperationException("Generated DDS KeyHash is null.")
            : null;
        if (key is not null && key.Length != 16)
            throw new InvalidOperationException("Generated DDS KeyHash must contain exactly 16 bytes.");
        unsafe
        {
            fixed (byte* p = bytes)
            fixed (byte* k = key)
            {
                int rc = key is null
                    ? Native.DwWrite(_handle, (IntPtr)p, (UIntPtr)bytes.Length, 0)
                    : Native.DwWriteKeyed(_handle, (IntPtr)p, (UIntPtr)bytes.Length,
                        (IntPtr)k, (UIntPtr)key.Length);
                StatusCheck.Check(rc, "DataWriter::Write");
            }
        }
    }

    // --- Keyed instance lifecycle (Spec §2.2.2.4.2.x) ---
    //
    // The C-FFI lifecycle path is key-hash-based: register/dispose/unregister
    // take the 16-byte XTypes key hash (§7.6.8) of the instance, which the
    // generated TypeSupport produces via KeyHash(sample). The typed traits
    // expose that here so the binding can drive the lifecycle without the caller
    // hand-rolling the key hash.

    private byte[] KeyHash(T sample)
    {
        if (_traits is ZeroDDS.IKeyHashProvider kp) return kp.KeyHashOf(sample!);
        throw new ZeroDDS.Core.UnsupportedException(
            "DataWriter::keyed-lifecycle requires a generated TypeSupport (IDdsTopicType<T>) " +
            "so the 16-byte key hash can be computed");
    }

    /// <summary>
    /// Informs DDS that the application will modify a particular instance,
    /// returning its <see cref="InstanceHandle"/> (Spec §2.2.2.4.2.5
    /// <c>register_instance</c>). The handle may be passed to subsequent
    /// dispose/unregister calls.
    /// </summary>
    public InstanceHandle RegisterInstance(T sample)
    {
        var key = KeyHash(sample);
        ulong h;
        unsafe
        {
            fixed (byte* p = key)
            {
                StatusCheck.Check(
                    Native.DwRegisterInstance(_handle, (IntPtr)p, (UIntPtr)key.Length, out h),
                    "DataWriter::RegisterInstance");
            }
        }
        return new InstanceHandle(h);
    }

    /// <summary>
    /// Looks up the <see cref="InstanceHandle"/> for an instance's key without
    /// registering it (Spec §2.2.2.4.2.10 <c>lookup_instance</c>).
    /// </summary>
    public InstanceHandle LookupInstance(T sample)
    {
        var key = KeyHash(sample);
        ulong h;
        unsafe
        {
            fixed (byte* p = key)
            {
                StatusCheck.Check(
                    Native.DwLookupInstance(_handle, (IntPtr)p, (UIntPtr)key.Length, out h),
                    "DataWriter::LookupInstance");
            }
        }
        return new InstanceHandle(h);
    }

    /// <summary>
    /// Reverses <see cref="RegisterInstance"/>: signals that the writer no longer
    /// has data for the instance (Spec §2.2.2.4.2.7 <c>unregister_instance</c>).
    /// Readers observe NOT_ALIVE_NO_WRITERS once no writer keeps it alive.
    /// </summary>
    public void UnregisterInstance(InstanceHandle handle) =>
        StatusCheck.Check(Native.DwUnregisterInstance(_handle, handle.Value),
            "DataWriter::UnregisterInstance");

    /// <summary>
    /// Unregisters by sample (resolves the key hash to a handle first).
    /// </summary>
    public void UnregisterInstance(T sample) =>
        UnregisterInstance(LookupInstance(sample));

    /// <summary>
    /// Unregisters with an explicit source timestamp
    /// (Spec §2.2.2.4.2.8 <c>unregister_instance_w_timestamp</c>).
    /// </summary>
    public void UnregisterInstance(InstanceHandle handle, Time sourceTimestamp) =>
        StatusCheck.Check(
            Native.DwUnregisterInstanceWTimestamp(_handle, handle.Value,
                sourceTimestamp.Sec, sourceTimestamp.Nanosec),
            "DataWriter::UnregisterInstance(w_timestamp)");

    /// <summary>
    /// Disposes the instance carried by <paramref name="sample"/>: readers
    /// observe NOT_ALIVE_DISPOSED (Spec §2.2.2.4.2.13 <c>dispose</c>). The key
    /// hash identifies the instance.
    /// </summary>
    public void DisposeInstance(T sample)
    {
        var key = KeyHash(sample);
        unsafe
        {
            fixed (byte* p = key)
            {
                StatusCheck.Check(Native.DwDispose(_handle, (IntPtr)p, 0),
                    "DataWriter::DisposeInstance");
            }
        }
    }

    /// <summary>
    /// Disposes the instance with an explicit source timestamp
    /// (Spec §2.2.2.4.2.14 <c>dispose_w_timestamp</c>).
    /// </summary>
    public void DisposeInstance(T sample, Time sourceTimestamp)
    {
        var key = KeyHash(sample);
        unsafe
        {
            fixed (byte* p = key)
            {
                StatusCheck.Check(
                    Native.DwDisposeWTimestamp(_handle, (IntPtr)p, 0,
                        sourceTimestamp.Sec, sourceTimestamp.Nanosec),
                    "DataWriter::DisposeInstance(w_timestamp)");
            }
        }
    }

    /// <summary>Wait for acknowledgments.</summary>
    public void WaitForAcks(Duration timeout) =>
        StatusCheck.Check(Native.DwWaitForAcks(_handle, timeout.TotalMilliseconds),
            "DataWriter::WaitForAcks");

    /// <summary>Wait for matched.</summary>
    public void WaitForMatched(int min, Duration timeout) =>
        StatusCheck.Check(Native.DwWaitForMatched(_handle, min, timeout.TotalMilliseconds),
            "DataWriter::WaitForMatched");

    /// <summary>Assert liveliness.</summary>
    public void AssertLiveliness() =>
        StatusCheck.Check(Native.DwAssertLiveliness(_handle), "DataWriter::AssertLiveliness");

    /// <summary>Publication-matched-status.</summary>
    public ZeroDDS.Status.PublicationMatchedStatus GetPublicationMatchedStatus()
    {
        StatusCheck.Check(Native.DwGetPublicationMatchedStatus(_handle, out var s),
            "DataWriter::GetPublicationMatchedStatus");
        return new ZeroDDS.Status.PublicationMatchedStatus(
            s.TotalCount, s.TotalCountChange, s.CurrentCount, s.CurrentCountChange,
            new InstanceHandle(s.LastSubscriptionHandle));
    }

    /// <summary>Liveliness-lost status.</summary>
    public ZeroDDS.Status.LivelinessLostStatus GetLivelinessLostStatus()
    {
        StatusCheck.Check(Native.DwGetLivelinessLostStatus(_handle, out var s),
            "DataWriter::GetLivelinessLostStatus");
        return new ZeroDDS.Status.LivelinessLostStatus(s.TotalCount, s.TotalCountChange);
    }

    /// <summary>Offered-deadline-missed status.</summary>
    public ZeroDDS.Status.OfferedDeadlineMissedStatus GetOfferedDeadlineMissedStatus()
    {
        StatusCheck.Check(Native.DwGetOfferedDeadlineMissedStatus(_handle, out var s),
            "DataWriter::GetOfferedDeadlineMissedStatus");
        return new ZeroDDS.Status.OfferedDeadlineMissedStatus(
            s.TotalCount, s.TotalCountChange, new InstanceHandle(s.LastInstanceHandle));
    }

    /// <summary>Offered-incompatible-QoS status.</summary>
    public ZeroDDS.Status.OfferedIncompatibleQosStatus GetOfferedIncompatibleQosStatus()
    {
        StatusCheck.Check(Native.DwGetOfferedIncompatibleQosStatus(_handle, out var s),
            "DataWriter::GetOfferedIncompatibleQosStatus");
        return new ZeroDDS.Status.OfferedIncompatibleQosStatus(
            s.TotalCount, s.TotalCountChange, s.LastPolicyId);
    }

    public void Dispose()
    {
        if (_disposed) return;
        _disposed = true;
        if (_handle != IntPtr.Zero)
        {
            Native.PubDeleteDatawriter(_publisher, _handle);
            _handle = IntPtr.Zero;
        }
        GC.SuppressFinalize(this);
    }
    ~DataWriter() { Dispose(); }
}
