// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! AsyncPublisher — newtype.

use alloc::sync::Arc;

use zerodds_dcps::{DataWriterQos, DdsType, EndpointQosArg, Publisher, Result, Topic};

use crate::AsyncDataWriter;

/// Async wrapper around `Publisher`.
#[derive(Clone)]
pub struct AsyncPublisher {
    inner: Arc<Publisher>,
}

impl AsyncPublisher {
    pub(crate) fn from_sync(inner: Publisher) -> Self {
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Creates a DataWriter, as [`Publisher::create_datawriter`]: `qos` is a
    /// [`DataWriterQos`] value, [`crate::DATAWRITER_QOS_DEFAULT`] (the
    /// publisher's default, or with `dcps.endpoint_qos_from_topic` the Topic
    /// QoS over it) or [`crate::DATAWRITER_QOS_USE_TOPIC_QOS`] (DDS 1.4
    /// §2.2.2.4.1.5).
    ///
    /// # Errors
    /// As `Publisher::create_datawriter`.
    pub fn create_datawriter<T: DdsType + Send + Sync + 'static>(
        &self,
        topic: &Topic<T>,
        qos: impl Into<EndpointQosArg<DataWriterQos>>,
    ) -> Result<AsyncDataWriter<T>> {
        let writer = self.inner.create_datawriter::<T>(topic, qos)?;
        Ok(AsyncDataWriter::from_sync(writer))
    }

    /// Returns the underlying sync variant.
    #[must_use]
    pub fn as_sync(&self) -> &Publisher {
        &self.inner
    }
}
