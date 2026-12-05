// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! AsyncSubscriber — newtype.

use alloc::sync::Arc;

use zerodds_dcps::{
    ContentFilteredTopic, DataReaderQos, DdsType, EndpointQosArg, Result, Subscriber, Topic,
};

use crate::AsyncDataReader;

/// Async wrapper around `Subscriber`.
#[derive(Clone)]
pub struct AsyncSubscriber {
    inner: Arc<Subscriber>,
}

impl AsyncSubscriber {
    pub(crate) fn from_sync(inner: Subscriber) -> Self {
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Creates a DataReader, as [`Subscriber::create_datareader`]: `qos` is
    /// a [`DataReaderQos`] value, [`crate::DATAREADER_QOS_DEFAULT`] (the
    /// subscriber's default, or with `dcps.endpoint_qos_from_topic` the Topic
    /// QoS over it) or [`crate::DATAREADER_QOS_USE_TOPIC_QOS`] (DDS 1.4
    /// §2.2.2.5.2.5).
    ///
    /// # Errors
    /// Same as `Subscriber::create_datareader`.
    pub fn create_datareader<T: DdsType + Send + Sync + 'static>(
        &self,
        topic: &Topic<T>,
        qos: impl Into<EndpointQosArg<DataReaderQos>>,
    ) -> Result<AsyncDataReader<T>> {
        let reader = self.inner.create_datareader::<T>(topic, qos)?;
        Ok(AsyncDataReader::from_sync(reader))
    }

    /// Creates a **content-filtered** DataReader: only samples for which
    /// `filter` returns `true` are delivered (via `take` / `take_stream` /
    /// `data_available_stream`). The async counterpart of
    /// [`zerodds_dcps::DataReader::with_filter`] (DDS 1.4 §2.2.2.5.4
    /// `ContentFilteredTopic`).
    ///
    /// `qos` as in [`Self::create_datareader`].
    ///
    /// # Errors
    /// Same as `Subscriber::create_datareader`.
    pub fn create_datareader_filtered<T, F>(
        &self,
        topic: &Topic<T>,
        qos: impl Into<EndpointQosArg<DataReaderQos>>,
        filter: F,
    ) -> Result<AsyncDataReader<T>>
    where
        T: DdsType + Send + Sync + 'static,
        F: Fn(&T) -> bool + Send + Sync + 'static,
    {
        let reader = self
            .inner
            .create_datareader::<T>(topic, qos)?
            .with_filter(filter);
        Ok(AsyncDataReader::from_sync(reader))
    }

    /// Creates a content-filtered DataReader from a [`ContentFilteredTopic`]
    /// (SQL subset), as [`Subscriber::create_datareader_with_cft`]: the
    /// reader announces the filter in its SEDP subscription
    /// (`PID_CONTENT_FILTER_PROPERTY`), delivers only the samples the
    /// expression accepts with the parameters current at delivery, and holds
    /// the ContentFilteredTopic, so that `delete_contentfilteredtopic`
    /// refuses while the reader exists (DDS 1.4 §2.2.2.2.1.8). `qos` as in
    /// [`Self::create_datareader`], the Topic QoS being that of the related
    /// topic.
    ///
    /// # Errors
    /// Same as `Subscriber::create_datareader_with_cft`.
    pub fn create_datareader_cft<T: DdsType + Send + Sync + 'static>(
        &self,
        cft: &ContentFilteredTopic<T>,
        qos: impl Into<EndpointQosArg<DataReaderQos>>,
    ) -> Result<AsyncDataReader<T>> {
        let reader = self.inner.create_datareader_with_cft::<T>(cft, qos)?;
        Ok(AsyncDataReader::from_sync(reader))
    }

    /// Returns the underlying sync variant.
    #[must_use]
    pub fn as_sync(&self) -> &Subscriber {
        &self.inner
    }
}
