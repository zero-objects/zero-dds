API Reference
=============

Pure-Python-Module
------------------

``zerodds.loader``
^^^^^^^^^^^^^^^^^^

.. automodule:: zerodds.loader
   :members:
   :undoc-members:
   :show-inheritance:

``zerodds.topic`` — ``IdlTopic`` / ``IdlWriter`` / ``IdlReader``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. automodule:: zerodds.topic
   :members:
   :undoc-members:
   :show-inheritance:

``zerodds.aio``
^^^^^^^^^^^^^^^

.. automodule:: zerodds.aio
   :members:
   :undoc-members:
   :show-inheritance:

``zerodds.sample_state`` / ``zerodds.view_state`` / ``zerodds.instance_state``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. automodule:: zerodds.sample_state
   :members:
   :undoc-members:
.. automodule:: zerodds.view_state
   :members:
   :undoc-members:
.. automodule:: zerodds.instance_state
   :members:
   :undoc-members:

PyO3-Extension-Module ``zerodds._core``
---------------------------------------

The native DCPS classes are mocked by this documentation configuration via
``autodoc_mock_imports = ["zerodds._core"]``. Building the extension with
``maturin develop`` does not automatically override that setting. This
documentation build therefore is not evidence that native signatures or
runtime behavior were exercised.

``DomainParticipantFactory``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.DomainParticipantFactory
   :members:
   :undoc-members:
   :show-inheritance:

``DomainParticipant``
^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.DomainParticipant
   :members:
   :undoc-members:
   :show-inheritance:

``Publisher``
^^^^^^^^^^^^^

.. autoclass:: zerodds.Publisher
   :members:
   :undoc-members:
   :show-inheritance:

``Subscriber``
^^^^^^^^^^^^^^

.. autoclass:: zerodds.Subscriber
   :members:
   :undoc-members:
   :show-inheritance:

``BytesTopic`` / ``BytesWriter`` / ``BytesReader``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.BytesTopic
   :members:
   :undoc-members:
.. autoclass:: zerodds.BytesWriter
   :members:
   :undoc-members:
.. autoclass:: zerodds.BytesReader
   :members:
   :undoc-members:

``ShapeTopic`` / ``ShapeWriter`` / ``ShapeReader`` / ``Shape``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.ShapeTopic
   :members:
   :undoc-members:
.. autoclass:: zerodds.ShapeWriter
   :members:
   :undoc-members:
.. autoclass:: zerodds.ShapeReader
   :members:
   :undoc-members:
.. autoclass:: zerodds.Shape
   :members:
   :undoc-members:

``GuardCondition`` / ``WaitSet``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.GuardCondition
   :members:
   :undoc-members:
.. autoclass:: zerodds.WaitSet
   :members:
   :undoc-members:

``SampleInfo`` / ``BytesContentFilteredTopic``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.SampleInfo
   :members:
   :undoc-members:
.. autoclass:: zerodds.BytesContentFilteredTopic
   :members:
   :undoc-members:

``KeyedTopic`` / ``KeyedWriter`` / ``KeyedReader`` / ``KeyedReading``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.KeyedTopic
   :members:
   :undoc-members:
.. autoclass:: zerodds.KeyedWriter
   :members:
   :undoc-members:
.. autoclass:: zerodds.KeyedReader
   :members:
   :undoc-members:
.. autoclass:: zerodds.KeyedReading
   :members:
   :undoc-members:

``DataWriterQos`` / ``DataReaderQos`` / ``TopicQos``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

``TopicQos`` is the argument of ``create_*_topic`` and of
``DomainParticipant.set_default_topic_qos``; ``get_qos()`` of a topic
returns one. The binding has no ``PublisherQos``, ``SubscriberQos`` or
``DomainParticipantQos`` class: publishers, subscribers and participants are
created with ``PUBLISHER_QOS_DEFAULT``, ``SUBSCRIBER_QOS_DEFAULT`` and
``PARTICIPANT_QOS_DEFAULT``.

.. autoclass:: zerodds.DataWriterQos
   :members:
   :undoc-members:
.. autoclass:: zerodds.DataReaderQos
   :members:
   :undoc-members:
.. autoclass:: zerodds.TopicQos
   :members:
   :undoc-members:

``QosPlaceholder`` — ``*_QOS_DEFAULT`` / ``*_USE_TOPIC_QOS``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

The placeholders of DDS 1.4 §2.3.3 are the module constants
``zerodds.TOPIC_QOS_DEFAULT``, ``zerodds.DATAWRITER_QOS_DEFAULT``,
``zerodds.DATAWRITER_QOS_USE_TOPIC_QOS``, ``zerodds.DATAREADER_QOS_DEFAULT``
and ``zerodds.DATAREADER_QOS_USE_TOPIC_QOS``, the five instances of
``QosPlaceholder``. ``create_*_topic`` takes a ``TopicQos`` or
``TOPIC_QOS_DEFAULT`` (the default the participant holds). Every
``create_*_writer`` / ``create_*_reader`` takes, as ``qos``:

- nothing, ``None`` or ``*_QOS_DEFAULT``: the default QoS the Publisher or
  Subscriber holds at the call (``set_default_datawriter_qos`` /
  ``set_default_datareader_qos``);
- ``*_QOS_USE_TOPIC_QOS``: that default with the Topic QoS copied over it;
- a ``DataWriterQos`` / ``DataReaderQos``: that QoS as it is.

With the runtime setting ``dcps.endpoint_qos_from_topic``
(``ZERODDS_ENDPOINT_QOS_FROM_TOPIC``) the default takes the Topic QoS as
``*_QOS_USE_TOPIC_QOS`` does (DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5).

.. autoclass:: zerodds.QosPlaceholder
   :members:
   :undoc-members:

``DataWriterListener`` / ``DataReaderListener``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.DataWriterListener
   :members:
   :undoc-members:
.. autoclass:: zerodds.DataReaderListener
   :members:
   :undoc-members:

``ReadCondition`` / ``QueryCondition``
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

.. autoclass:: zerodds.ReadCondition
   :members:
   :undoc-members:
.. autoclass:: zerodds.QueryCondition
   :members:
   :undoc-members:
