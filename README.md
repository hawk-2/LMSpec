# LMSpec

**Learning Management Specification**

An open, provider-independent specification for learning management systems.

[Documentation](https://hawk-2.github.io/docs/) · [Implementations](#implementations) · [Getting started](#getting-started) · [MIT License](LICENSE)

## Overview

LMSpec defines a common data model and service interface for interacting with learning management systems.

Educational platforms expose different APIs, authentication mechanisms, resource models, and capabilities. Applications that integrate with multiple platforms must otherwise implement and maintain separate integrations for each provider.

LMSpec establishes a shared contract between learning platforms and the applications that consume them.

Built on Protocol Buffers and gRPC, LMSpec provides strongly typed, language-independent interfaces for academic resources, classroom content, assignments, submissions, assessment, personal tasks, files, synchronization, and workload estimation.

LMSpec is not an LMS, an application framework, or a hosted service. It is a specification that independent implementations can adopt.

## Architecture

```mermaid
flowchart TB
    subgraph Providers["Learning platforms"]
        BB["Blackbaud"]
        GC["Google Classroom"]
        OTHER["Other providers"]
    end

    subgraph Adapters["Interoperability adapters"]
        CORVUS["Corvus"]
        MERLIN["Merlin"]
        CUSTOM["Independent adapters"]
    end

    SPEC["LMSpec"]

    subgraph Clients["Applications"]
        TALON["Talon"]
        KESTREL["Kestrel"]
        THIRD["Third-party clients"]
    end

    BB --> CORVUS
    GC --> MERLIN
    OTHER --> CUSTOM

    CORVUS --> SPEC
    MERLIN --> SPEC
    CUSTOM --> SPEC

    SPEC --> TALON
    SPEC --> KESTREL
    SPEC --> THIRD
```

Providers retain their existing infrastructure and APIs. Adapters translate provider-specific resources and operations into LMSpec-compatible messages and services.

Clients communicate with adapters through a common gRPC interface rather than implementing provider-specific integrations.

LMSpec does not require a centralized gateway or prescribe how adapters communicate with their upstream providers.

Native LMS implementations may also implement LMSpec directly.

## Design principles

### Provider independence

The specification does not depend on any particular learning platform, authentication system, application framework, or storage engine.

Provider-specific behavior belongs in adapters, not in client applications.

### Explicit semantics

Resources distinguish concepts that are frequently conflated by existing platforms, including:

- Courses and sections.
- Assignments and student-specific assignment progress.
- Submissions and grades.
- Published grades and draft assessment data.
- Assignment deadlines and student-specific deadline overrides.

Missing information must not be represented as a known value. Where supported by the schema, absent values remain absent rather than being replaced with assumptions.

### Capability-aware interoperability

Not every learning platform supports every operation.

LMSpec allows adapters to advertise supported methods, readable and writable fields, filtering capabilities, authorization requirements, concurrency guarantees, and implementation limitations.

A client should discover what an adapter supports instead of assuming that every provider implements the entire specification.

### Stable resource identity

Resources are identified using provider, instance, resource kind, and resource identifiers.

This prevents resources from unrelated platforms or installations from being accidentally treated as equivalent.

### Language independence

Protocol Buffers define the canonical wire contract. Generated bindings allow applications and adapters to be implemented in different programming languages without maintaining separate handwritten representations of the protocol.

### Compatibility

Changes to the specification are checked using Buf. Schema evolution should preserve existing field numbers, established semantics, and wire compatibility.

## Specification

LMSpec organizes its definitions into versioned Protocol Buffer packages.

| Package | Responsibility |
| --- | --- |
| `lmspec.common.v1` | Resource identity, metadata, content, references, and pagination |
| `lmspec.academic.v1` | Organizations, users, academic terms, courses, sections, and enrollments |
| `lmspec.classroom.v1` | Assignments, student progress, submissions, topics, materials, announcements, discussions, and personal tasks |
| `lmspec.assessment.v1` | Grades, grading values, feedback, and rubrics |
| `lmspec.files.v1` | File metadata and streaming transfers |
| `lmspec.provider.v1` | Provider discovery, connection information, and capabilities |
| `lmspec.sync.v1` | Snapshots, incremental changes, resource removals, and synchronization checkpoints |
| `lmspec.workload.v1` | Effort estimates, assignment decomposition, and workload information |

The Protocol Buffer definitions under [`proto/`](proto/) are the canonical specification.

## Resource model

LMSpec separates academic structure, instructional content, and student-specific state.

```mermaid
flowchart TD
    ORG["Organization"] --> COURSE["Course"]
    ORG --> TERM["Academic term"]

    COURSE --> SECTION["Section"]
    TERM --> SECTION

    SECTION --> ENROLLMENT["Enrollment"]
    USER["User"] --> ENROLLMENT

    SECTION --> ASSIGNMENT["Assignment"]
    SECTION --> TOPIC["Topic"]
    SECTION --> MATERIAL["Material"]
    SECTION --> ANNOUNCEMENT["Announcement"]

    ASSIGNMENT --> PROGRESS["Student assignment"]
    USER --> PROGRESS

    ASSIGNMENT --> SUBMISSION["Submission"]
    USER --> SUBMISSION

    ASSIGNMENT --> GRADE["Grade"]
    USER --> GRADE

    ASSIGNMENT --> WORKLOAD["Workload"]
```

This diagram illustrates the principal relationships rather than every resource or field defined by the specification.

### Resource references

A resource reference identifies an object within a particular provider instance.

```protobuf
message ResourceRef {
  string provider_id = 1;
  string instance_id = 2;
  ResourceKind kind = 3;
  string resource_id = 4;
}
```

For example, an assignment exposed by a Blackbaud adapter might have the following identity:

```json
{
  "providerId": "blackbaud",
  "instanceId": "example-school",
  "kind": "RESOURCE_KIND_ASSIGNMENT",
  "resourceId": "12345"
}
```

Resource identifiers are opaque to clients. Their interpretation and construction are the responsibility of the adapter.

### Assignments and student progress

An assignment describes instructional work published to a class.

A student assignment describes an individual student's relationship to that work, including progress, effective deadlines, completion information, and references to submissions or grades.

Separating these resources allows applications to represent shared instructional content without conflating it with individual student state.

### Content

LMSpec supports structured content containing text, file references, and links.

Adapters can preserve rich instructional content without requiring clients to understand the original provider's response format.

### Assessment

Grades support multiple representations, including points, percentages, textual evaluations, and pass/fail results.

Unknown maximum scores, unpublished grades, and absent assessment information remain distinguishable.

## Services

| Service | Purpose |
| --- | --- |
| `AcademicService` | Discover academic resources and users |
| `ClassroomService` | Read and manage instructional content, assignments, and submissions |
| `TaskService` | Manage personal tasks |
| `AssessmentService` | Access and manage grades and rubrics |
| `FileService` | Retrieve file metadata and transfer file contents |
| `ProviderService` | Discover provider information and supported capabilities |
| `SyncService` | Retrieve snapshots and incremental resource changes |
| `WorkloadService` | Access and manage workload estimates |

The presence of a service or method in the specification does not imply that every adapter supports it.

## Capability discovery

Clients should use `ProviderService` to discover an adapter's capabilities before attempting provider-dependent operations.

An adapter may expose a method as fully supported, partially supported, or unsupported.

Capability information can describe:

- Supported resource operations.
- Authorization requirements.
- Readable and writable fields.
- Supported filters.
- Pagination and payload limits.
- Idempotency support.
- Concurrency guarantees.
- Provider-specific limitations.

For example, a read-only Google Classroom adapter may expose assignments and grades without supporting assignment creation or submission mutations.

A client can use this information to disable unsupported actions while retaining the same underlying application logic.

## Synchronization

LMSpec defines interfaces for both snapshot-based and incremental synchronization.

Snapshots allow clients to retrieve an initial collection of resources. Incremental synchronization allows clients to consume subsequent updates and removals using opaque checkpoints.

The synchronization model accounts for duplicate event delivery, expired checkpoints, resource removals, and differing provider consistency guarantees.

Adapters must not interpret an incomplete upstream response as evidence that previously observed resources have been deleted.

Synchronization support is implementation-dependent and must be discovered through provider capabilities.

## Getting started

### Prerequisites

- [Buf CLI](https://buf.build/docs/cli/)
- [Rust](https://www.rust-lang.org/tools/install), for the Rust bindings
- Git

Additional language runtimes and dependencies may be required when consuming the generated TypeScript or Python bindings.

### Clone the repository

```sh
git clone https://github.com/hawk-2/LMSpec.git
cd LMSpec
```

### Validate the specification

```sh
buf build
buf lint
```

Check formatting:

```sh
buf format --diff --exit-code
```

### Generate bindings

```sh
buf generate
```

The configured generation pipeline produces TypeScript and Python bindings under `bindings/`.

Rust bindings are generated during the Cargo build using the Protocol Buffer descriptor set produced by Buf.

```sh
cargo build
cargo test
```

### Check compatibility

When modifying the specification, check for breaking changes against the appropriate baseline.

For example, from a feature branch with an unchanged local `main` branch:

```sh
buf breaking --against '.git#branch=main'
```

## Language bindings

### Rust

The Rust crate uses Prost and Tonic to provide generated messages, enumerations, gRPC clients, and server interfaces.

Add LMSpec as a Git dependency:

```toml
[dependencies]
lmspec = { git = "https://github.com/hawk-2/LMSpec.git", branch = "main" }
```

For reproducible builds, pin the dependency to a reviewed commit or release.

Generated packages are exposed through the crate:

```rust
use lmspec::common::v1::ResourceRef;
use lmspec::classroom::v1::Assignment;
use lmspec::academic::v1::Course;
```

Generated gRPC clients can connect directly to compatible adapters:

```rust
use lmspec::classroom::v1::{
    classroom_service_client::ClassroomServiceClient,
    ListAssignmentsRequest,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client =
        ClassroomServiceClient::connect("http://127.0.0.1:50051")
            .await?;

    let response = client
        .list_assignments(ListAssignmentsRequest::default())
        .await?
        .into_inner();

    println!("{response:#?}");

    Ok(())
}
```

This example assumes a running adapter that permits unauthenticated local requests, such as a synthetic fixture service. Authenticated adapters require the appropriate connection metadata.

The consuming application also needs Tokio with the runtime and macro features enabled.

### TypeScript

TypeScript bindings are generated using Protobuf-ES.

```sh
buf generate
```

Generated definitions are available under:

```text
bindings/typescript/
```

Applications can use the generated message definitions with compatible Protocol Buffer and RPC tooling.

Browser applications require a compatible transport, such as a gRPC-Web or Connect-compatible endpoint. A native gRPC server alone is not sufficient for direct browser access.

### Python

Python message definitions and gRPC bindings are generated under:

```text
bindings/python/
```

The generated bindings can be consumed using the corresponding Protocol Buffers and gRPC Python runtimes.

## Implementing an adapter

An LMSpec adapter translates an existing learning platform into the specification's resource and service model.

A typical adapter consists of four layers:

```text
Provider API
    │
    ▼
Provider client
    │
    ▼
Normalization and resource mapping
    │
    ▼
LMSpec gRPC services
    │
    ▼
Client applications
```

An adapter implementation should:

1. Establish an authorized connection to its upstream provider.
2. Assign stable, provider-scoped resource identities.
3. Translate upstream resources into LMSpec messages.
4. Implement the applicable gRPC service methods.
5. Advertise supported operations through `ProviderService`.
6. Preserve unknown values and provider limitations.
7. Return appropriate gRPC errors for unsupported or unsuccessful operations.
8. Test resource mappings and service behavior using synthetic fixtures.

Adapters are not required to implement every service.

Partial implementations are expected where upstream platforms impose restrictions. However, unsupported behavior should be explicit rather than silently simulated.

See [Corvus](https://github.com/hawk-2/Corvus) for an existing Rust adapter implementation.

## Implementing a client

An LMSpec client communicates with one or more compatible adapters through generated bindings.

Clients should:

- Discover capabilities before enabling provider-dependent functionality.
- Treat resource references as opaque identifiers.
- Preserve distinctions between absent and known values.
- Follow pagination until all requested resources have been retrieved.
- Handle unsupported operations and authorization failures explicitly.
- Avoid assumptions about provider-specific resource formats.
- Use synchronization services only when supported.

Clients may maintain their own local state, presentation models, scheduling systems, and application-specific functionality independently of LMSpec.

See [Kestrel](https://github.com/hawk-2/kestrel) for a terminal-based LMSpec client.

## Implementations

LMSpec is developed as part of the Hawk² open-source ecosystem.

| Project | Description | Status |
| --- | --- | --- |
| [Corvus](https://github.com/hawk-2/Corvus) | Blackbaud interoperability adapter | Implemented |
| [Merlin](https://github.com/hawk-2/merlin) | Google Classroom interoperability adapter | Design stage |
| [Kestrel](https://github.com/hawk-2/kestrel) | Terminal-based LMSpec client | Implemented |
| [Talon](https://github.com/hawk-2/TalonLMS) | Extensible learning management system | In development |

These projects are independent implementations. LMSpec does not require any of them.

## Project structure

```text
LMSpec/
├── proto/
│   └── lmspec/
│       ├── common/
│       ├── academic/
│       ├── classroom/
│       ├── assessment/
│       ├── files/
│       ├── provider/
│       ├── sync/
│       └── workload/
├── bindings/
│   ├── typescript/
│   └── python/
├── src/
├── build.rs
├── buf.yaml
├── buf.gen.yaml
├── Cargo.toml
└── LICENSE
```

The schema is maintained separately from generated language bindings.

Changes to resource definitions and service contracts should be made in the Protocol Buffer sources rather than generated files.

## Project status

LMSpec is currently in early development.

The specification provides a working foundation for interoperable LMS adapters and clients, but its public contracts may evolve before a stable 1.0 release.

Existing implementations support different subsets of the specification. The presence of a resource or service definition does not guarantee that a particular provider exposes equivalent functionality.

## Contributing

Contributions are welcome, including:

- Additional provider implementations.
- Improvements to resource semantics.
- Compatibility and conformance tests.
- Language bindings and integration examples.
- Documentation and specification clarifications.

Changes to the specification should address a concrete interoperability requirement.

Before submitting schema changes, consider their effects on existing adapters, clients, generated bindings, and wire compatibility.

Run the relevant validation checks before submitting a contribution:

```sh
buf build
buf lint
buf format --diff --exit-code
buf generate

cargo fmt --all -- --check
cargo check --locked
cargo test --locked
```

## Documentation

Additional documentation is available on the [Hawk² documentation site](https://hawk-2.github.io/docs/).

## License

LMSpec is distributed under the [MIT License](LICENSE).

Copyright © 2026 Hawk².

---

Developed by [Hawk²](https://github.com/hawk-2).

**Different platforms. One specification.**


[Per-request authorization and credential lifetimes](docs/authorization.md)
