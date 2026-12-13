# Personal tasks

A PersonalTask has its own resource reference and an owner with resource kind USER. A section, when present, has resource kind SECTION and provides context. A task is private to its owner unless the provider authorizes another principal. A create request may omit the owner to use the caller. Returned tasks identify their owner.

TaskService follows the common page token and filter conventions. Repeated progress or priority filters use OR within a field. Distinct fields combine with AND. Providers advertise supported filters and readable and writable fields through ProviderService. Task priority and timestamps are absent when the provider cannot supply them.

Update masks select mutable fields. Identity, ownership, and observed completion time are resource state. Providers assign resource identity and may record a completion timestamp only when supported by their source. Omitting a nullable field selected by the mask clears it when the provider supports clearing. Conditional writes use the resource ETag when advertised. A provider that honors a request ID documents its retry and idempotency guarantees through its method capability. Clients should use optional write controls only when advertised.

Personal tasks may appear in SyncService snapshots and upserts when the provider supports that resource kind and the scope authorizes the task owner. A removed personal task is identified by its personal-task resource reference.
