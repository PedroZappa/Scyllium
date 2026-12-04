# Scyllium — Implementation Specification

**Document:** `SPEC.md`  
**Project:** Scyllium  
**Product description:** Open-source real-time visualization runtime for creative systems  
**Status:** Architecture and implementation specification  
**Initial platforms:** Linux and macOS  
**Primary initial integration:** Strudel  
**Initial presentation:** Terminal graphics  
**Core implementation language:** Rust  
**Integration languages:** Lua and TypeScript/JavaScript

---

# 1. Project Overview

## 1.1. Vision

Scyllium is an extensible, editor-independent, real-time visualization runtime designed for creative coding environments, live-coding systems, music applications, generative graphics and interactive installations.

Its purpose is to transform structured events, temporal information, audio-related data and external visual computations into continuously evolving visual output.

Scyllium must operate independently of any particular editor, programming language, creative environment or presentation backend.

Strudel is the first integration target, not the defining purpose of the project.

The architecture must accommodate future integrations with:

- Hydra.
- Other live-coding environments.
- Audio applications and DSP systems.
- Generative graphics environments.
- External creative coding applications.
- Standalone visualization clients.
- Interactive installations.

The project should provide a reusable visualization infrastructure rather than a collection of editor-specific visual effects.

## 1.2. Core principle

> The visualization engine should understand visualization data, not the editor that happens to display it.

The runtime must be independent of Neovim and Strudel.

Integrations provide data and context. Scyllium manages visualization, timing, rendering, resource management and presentation.

## 1.3. Product identity

Official product name: **Scyllium**

The runtime component may be referred to as **Scyllium Engine** when distinguishing it from the wider ecosystem.

The product name should not be expanded into a language-specific or editor-specific name.

Examples:

- Scyllium Engine
- Scyllium Render
- Scyllium Hydra
- Scyllium Strudel
- Scyllium.nvim

The project name and branding remain subject to trademark and namespace clearance. Do not make irreversible branding decisions, register public identifiers or publish packages without explicit authorization.

## 1.4. Project philosophy

Scyllium must prioritize:

1. Architectural independence.
2. Maintainability.
3. Extensibility without unnecessary abstraction.
4. Predictable real-time behavior.
5. Explicit interfaces and contracts.
6. Reliable lifecycle and resource management.
7. Low integration overhead.
8. Testability and reproducibility.
9. Cross-platform support.
10. Clear separation between native functionality and external execution environments.

Avoid building a framework for hypothetical requirements. Design stable extension boundaries where justified, but implement complexity only when supported by concrete use cases.

---

# 2. Scope and Goals

## 2.1. Primary goals

Scyllium must eventually provide:

- An independent visualization runtime.
- A stable communication protocol.
- A real-time event infrastructure.
- A shared timeline and clock service.
- A modular visualization system.
- A scene and composition system.
- A rendering abstraction.
- Multiple frame providers.
- Terminal presentation through the Kitty Graphics Protocol.
- Neovim integration.
- Strudel runtime integration.
- Hydra execution and compatibility.
- Audio analysis integration.
- Extensible native visualization modules.
- Performance monitoring and diagnostics.
- Headless operation for testing and benchmarking.

## 2.2. Initial platform targets

Priority:

1. Linux.
2. macOS.
3. Windows as a future target.

Linux and macOS must be first-class platforms.

Do not introduce platform-specific assumptions into the core architecture.

## 2.3. Initial presentation target

The initial user-facing presentation environment is the terminal.

Primary terminals:

- Ghostty.
- Kitty.

Other terminals supporting compatible graphics protocols may be considered later.

tmux compatibility must be tested independently. Do not assume that terminal graphics support is transparently forwarded through multiplexers.

## 2.4. Explicit non-goals

The initial implementation is not intended to:

- Replace Strudel.
- Replace Hydra.
- Implement a new live-coding language.
- Implement a general-purpose audio workstation.
- Implement a complete audio engine.
- Become a Neovim-only visualization plugin.
- Depend on a browser for native visualizations.
- Implement a general-purpose package manager for third-party modules.
- Require a graphical companion application.
- Require a GPU for basic operation.

---

# 3. Architectural Principles

## 3.1. Separation of concerns

The architecture must distinguish five major layers:

1. Integration adapters.
2. Communication and transport.
3. Visualization runtime.
4. Rendering abstraction.
5. Presentation backends.

Each layer must have explicit responsibilities and stable interfaces.

## 3.2. Runtime independence

The engine must be capable of:

- Starting independently.
- Running without an editor.
- Running without Strudel.
- Running without a terminal presentation backend.
- Operating in headless mode.
- Accepting multiple future clients.
- Running native visualizations without a browser.

Neovim must never be responsible for rendering algorithms or runtime orchestration.

## 3.3. Execution isolation

External execution environments must not compromise the core runtime.

In particular, Hydra execution must be isolated behind a process and protocol boundary.

A failure in an external renderer must not crash the engine or its editor client.

## 3.4. Explicit contracts

Every major subsystem must define:

- Responsibilities.
- Public interfaces.
- Input and output contracts.
- Ownership rules.
- Lifecycle.
- Error behavior.
- Resource limits.
- Test requirements.

Avoid implicit cross-module dependencies.

## 3.5. Real-time considerations

The runtime must avoid:

- Unbounded queues.
- Blocking editor operations.
- Blocking rendering operations on IPC.
- Uncontrolled frame accumulation.
- Unnecessary frame copies.
- Uncontrolled background processes.
- Rendering when no consumer needs frames.

Event processing and frame presentation must be independently scheduled.

---

# 4. High-Level Architecture

## 4.1. Conceptual architecture

```text
                    CREATIVE ENVIRONMENTS
                              |
             +----------------+----------------+
             |                |                |
          Strudel           Neovim         External Apps
             |                |                |
       Strudel Adapter   Neovim Client    External Client
             |                |                |
             +----------------+----------------+
                              |
                       COMMUNICATION
                       JSON-RPC 2.0
                              |
                       SCYLLIUM ENGINE
                              |
        +---------------------+---------------------+
        |                     |                     |
    Lifecycle             Timeline             Event System
        |                     |                     |
        +---------------------+---------------------+
                              |
                     VISUALIZATION RUNTIME
                              |
        +---------------------+---------------------+
        |                     |                     |
      Modules              Scenes              Scheduler
        |                     |                     |
        +---------------------+---------------------+
                              |
                      RENDERING SYSTEM
                              |
        +---------------------+---------------------+
        |                     |                     |
    CPU Renderer          Hydra Provider       Future GPU
        |                     |                     |
        +---------------------+---------------------+
                              |
                         FRAME PIPELINE
                              |
                         COMPOSITOR
                              |
                      PRESENTATION BACKEND
                              |
                    KITTY GRAPHICS PROTOCOL
                              |
                          TERMINAL
```

## 4.2. Major components

| Component | Primary responsibility |
|---|---|
| Scyllium Engine | Runtime orchestration |
| Protocol | Client communication |
| Timeline | Temporal synchronization |
| Event System | Event delivery and subscriptions |
| Module System | Visualization modules |
| Scene System | Composition and organization |
| Scheduler | Animation and frame scheduling |
| Frame Providers | Produce image frames |
| Compositor | Combine visual layers |
| Presentation Backend | Display frames |
| Integrations | Connect external creative systems |

---

# 5. Technology Stack

## 5.1. Core

Primary language: Rust.

Use a modern, stable Rust toolchain.

Requirements:

- Stable Rust.
- Async-capable architecture.
- Explicit error types.
- Strong ownership boundaries.
- Minimal dependencies.
- Cross-platform support.
- Comprehensive automated tests.

Do not introduce dependencies without a concrete architectural or implementation justification.

## 5.2. Integration technologies

| Integration | Technology |
|---|---|
| Neovim | Lua |
| Strudel | TypeScript / JavaScript |
| Hydra | Existing JavaScript implementation |
| Core runtime | Rust |
| Native shaders | WGSL, when introduced |
| IPC | JSON-RPC 2.0 |
| Configuration | TOML initially |

## 5.3. Rendering technology

Initial rendering:

- CPU-based rasterization.
- RGBA8 output.
- Terminal graphics presentation.

Future rendering:

- wgpu.
- WGSL.
- GPU-assisted composition.
- Procedural geometry.
- Advanced particle systems.

GPU acceleration must be introduced based on profiling and demonstrated benefits.

## 5.4. Hydra execution

Investigate:

1. Headless Chromium with WebGL.
2. Native JavaScript runtime with a compatible WebGL implementation.
3. Other viable execution environments.

Headless Chromium is the first compatibility prototype, not an irreversible architectural dependency.

The Hydra execution environment must remain isolated from the core runtime.

## 5.5. Dependency policy

Before selecting dependencies:

- Investigate maintenance status.
- Check licenses.
- Check platform support.
- Check performance implications.
- Evaluate security implications.
- Assess whether existing standard-library functionality is sufficient.

Do not bundle or redistribute third-party code without reviewing its license and dependency obligations.

In particular, investigate the licenses of Hydra, Strudel Hydra integrations and their transitive dependencies before redistribution.

---

# 6. Process Architecture

## 6.1. Initial process model

Use a small multi-process architecture.

### Process A: Neovim client

Responsibilities:

- User interface.
- Commands and keymaps.
- Engine lifecycle requests.
- Connection management.
- Forwarding relevant editor context.
- Terminal presentation management.
- Status and error reporting.

The client must remain lightweight.

### Process B: Scyllium Engine

Responsibilities:

- Protocol server.
- Runtime lifecycle.
- Event infrastructure.
- Timeline.
- Module registry.
- Scene management.
- Scheduling.
- Frame management.
- Composition.
- Presentation coordination.
- Diagnostics and telemetry.

### Process C: Hydra worker

Responsibilities:

- Execute existing Hydra code.
- Maintain its WebGL context.
- Manage Hydra buffers and resources.
- Produce frames.
- Report execution failures.
- Respond to lifecycle and control requests.

The Hydra worker must be independently restartable.

### Strudel adapter

Initially runs within the Strudel JavaScript runtime.

Responsibilities:

- Expose relevant playback events.
- Supply pattern and event metadata.
- Supply musical time.
- Translate Strudel-specific concepts into Scyllium's normalized event model.

Avoid creating a permanently running Strudel service unless future requirements justify it.

## 6.2. Runtime lifecycle

Define explicit lifecycle states:

```text
STOPPED
   |
   v
STARTING
   |
   v
READY
   |
   v
ACTIVE
   |
   v
STOPPING
   |
   v
STOPPED
```

Additional error and degraded states must be represented explicitly.

Requirements:

- Startup must be observable.
- Initialization failures must be reported.
- Shutdown must release resources.
- Clients must be able to query runtime state.
- A client disconnect must not automatically terminate a shared runtime.
- The engine must support reconnection.
- Worker failures must not crash the engine.

## 6.3. Process supervision

The Neovim integration may start the engine, but must not assume exclusive ownership.

The runtime should support:

- Connecting to an existing instance.
- Starting an instance when none exists.
- Detecting stale sockets.
- Detecting process termination.
- Reconnection.
- Graceful shutdown.
- Cleanup of owned processes.
- Explicit ownership and shutdown policies.

Avoid terminating an engine that may be serving other clients.

---

# 7. Communication Protocol

## 7.1. Transport

Initial transport:

**JSON-RPC 2.0 over local Unix domain sockets.**

The transport abstraction must allow future alternatives.

Windows support may require named pipes or another appropriate local IPC mechanism.

## 7.2. Protocol requirements

The protocol must support:

- Requests.
- Responses.
- Notifications.
- Bidirectional communication.
- Runtime discovery.
- Capability negotiation.
- Error reporting.
- Lifecycle operations.
- Event subscriptions.
- Module discovery.
- Scene operations.
- Frame metadata.
- Diagnostics.

## 7.3. Protocol versioning

Every client and server must expose protocol compatibility information.

Define:

- Protocol major version.
- Protocol minor version.
- Supported capabilities.
- Optional features.
- Compatibility behavior.

Breaking changes require a major version increment.

Additive, backward-compatible features may increment the minor version.

Unknown optional capabilities must not cause connection failure.

## 7.4. Initial API surface

Proposed method families:

```text
system.initialize
system.capabilities
system.status
system.shutdown

runtime.start
runtime.stop
runtime.restart

module.list
module.describe
module.load
module.unload
module.activate
module.deactivate
module.configure

scene.create
scene.delete
scene.activate
scene.configure
scene.list

timeline.get
timeline.update
timeline.subscribe

events.subscribe
events.unsubscribe

renderer.list
renderer.describe
renderer.status

presentation.open
presentation.close
presentation.resize

diagnostics.status
diagnostics.metrics
diagnostics.logs
```

These are conceptual API names. Final naming and schemas must be documented before implementation.

## 7.5. Error handling

Use explicit, structured errors.

Every error should provide, where applicable:

- Error code.
- Human-readable message.
- Component.
- Operation.
- Recoverability.
- Relevant context.

Never silently discard errors.

Distinguish:

- Invalid requests.
- Unsupported operations.
- Missing capabilities.
- Runtime failures.
- Worker failures.
- Resource exhaustion.
- Transport failures.
- Version incompatibility.

## 7.6. High-frequency transport

JSON-RPC is appropriate for control and ordinary event metadata.

It should not automatically become the transport for large, high-frequency audio buffers or raw frame payloads.

Future binary transport may use:

- Shared memory.
- Memory-mapped buffers.
- Dedicated local streaming channels.
- Other measured alternatives.

Do not implement binary transport prematurely.

---

# 8. Event System

## 8.1. Purpose

The event system provides a normalized representation of information from external creative environments.

Modules should subscribe to relevant event types rather than depend directly on Strudel or editor-specific implementations.

## 8.2. Normalized event model

Define a common event representation.

Conceptual example:

```json
{
  "type": "musical.event",
  "source": "strudel",
  "sequence": 1234,
  "timestamp_ns": 1234567890,
  "musical_position": {
    "cycle": 12,
    "begin": 0.25,
    "end": 0.5
  },
  "data": {
    "instrument": "bd"
  }
}
```

The example is illustrative, not a final schema.

The implementation must define:

- Event identity.
- Source identity.
- Sequence ordering.
- Runtime timestamp.
- Optional musical position.
- Event payload.
- Schema version.
- Optional metadata.

Keep normalized event semantics independent of Strudel internals.

## 8.3. Event categories

Initial categories:

- Pattern metadata.
- Musical events.
- Playback state.
- Cycle position.
- Runtime state.
- Renderer state.
- Audio metrics.
- User interaction.
- Diagnostics.

Future categories may include:

- MIDI events.
- OSC events.
- External sensor data.
- Installation interaction data.
- Spatial position data.

## 8.4. Delivery semantics

Different event categories require different delivery behavior.

| Category | Delivery semantics |
|---|---|
| Pattern structure | Reliable |
| Playback state | Reliable |
| Musical events | Ordered and timestamped |
| Current cycle position | Latest value wins |
| Audio metrics | Latest value wins |
| Frame updates | Latest frame wins |

Queues must be bounded.

Backpressure must be explicit.

Dropping obsolete frame updates is preferable to accumulating frames that can no longer be presented in time.

Do not apply the same delivery policy indiscriminately to every event category.

## 8.5. Subscriptions

Modules declare the event categories they require.

The runtime should:

- Track active subscriptions.
- Avoid unnecessary event processing.
- Remove subscriptions during module deactivation.
- Prevent stale subscriptions after failures.
- Support efficient dispatch.
- Expose subscription diagnostics.

---

# 9. Timeline and Clock Service

## 9.1. Purpose

Scyllium needs a shared temporal model for synchronizing musical events, animation and frame presentation.

Do not couple frame rate to musical event frequency.

## 9.2. Three temporal domains

### Runtime time

A monotonic clock used for:

- Scheduling.
- Animation.
- Timeouts.
- Performance measurements.
- Runtime event timestamps.

Never use wall-clock time as the primary animation clock.

### Musical time

Supplied by the integration adapter.

For Strudel, this may include:

- Cycle.
- Beat.
- Subdivision.
- Event position.
- Event duration.
- Playback state.

### Presentation time

Used to schedule frame generation and presentation.

The runtime must map musical information onto its monotonic clock where appropriate.

## 9.3. Synchronization requirements

- One authoritative monotonic runtime clock.
- Musical position supplied by the relevant adapter.
- Explicit mapping between musical and runtime time.
- Independent frame scheduling.
- No assumption that one event corresponds to one frame.
- No assumption that one frame corresponds to one event.
- Graceful behavior during pauses, seeks and tempo changes.

## 9.4. Future capabilities

Allow future integrations to provide:

- Tempo.
- Time signatures.
- Beat grids.
- External clock synchronization.
- MIDI Clock.
- Audio-derived timing.
- Sensor-driven timing.

Do not implement all timing integrations in the initial runtime.

---

# 10. Visualization Module System

## 10.1. Purpose

Modules are reusable visualization units.

They consume declared inputs, maintain state and produce visual output.

## 10.2. Module categories

### Native modules

Implemented using Scyllium's native runtime and rendering abstractions.

Examples:

- Pattern timeline.
- Mini-notation explorer.
- Cycle viewer.
- Event monitor.
- Oscilloscope.
- FFT spectrum.
- Waveform.
- Particle systems.
- Procedural geometry.
- Native shader visualizations.

### External execution modules

Integrate external visualization environments.

Examples:

- Hydra.
- Future shader runtimes.
- Other creative coding environments.

External execution modules must communicate through stable provider interfaces.

## 10.3. Module descriptor

Every module must declare:

- Unique ID.
- Display name.
- Description.
- Version.
- Required capabilities.
- Input requirements.
- Event subscriptions.
- Configuration schema.
- Default parameters.
- Resource requirements.
- Rendering capabilities.
- Lifecycle behavior.

## 10.4. Lifecycle

Define an explicit lifecycle:

```text
DISCOVER
   |
INITIALIZE
   |
CONFIGURE
   |
ACTIVATE
   |
UPDATE
   |
RENDER
   |
DEACTIVATE
   |
DESTROY
```

The actual lifecycle must support transitions appropriate to the module.

Modules must release resources when deactivated or destroyed.

## 10.5. Module isolation

Native modules operate within the engine's module environment.

External modules operate through their respective execution adapters.

Third-party extension support must be considered in the interface design, but a general-purpose extension installer and package manager are outside the initial implementation scope.

## 10.6. Module examples

### Pattern Timeline

Displays musical events along a temporal axis.

### Mini-Notation Explorer

Displays parsed pattern structure and hierarchical relationships.

### Cycle Viewer

Visualizes current cycle position and pattern progression.

### Event Monitor

Displays normalized event activity.

### Oscilloscope

Displays audio waveform information when an audio input provider exists.

### Spectrum

Displays FFT information when an audio analysis provider exists.

### Hydra Visualizer

Executes existing Hydra visual programs and presents their output.

---

# 11. Scene System

## 11.1. Purpose

Scenes organize visualization modules into a composable presentation.

A scene may contain one or multiple modules.

## 11.2. Scene responsibilities

- Module instances.
- Module configuration.
- Layout.
- Layer ordering.
- Animation state.
- Shared parameters.
- Input subscriptions.
- Rendering configuration.

## 11.3. Scene composition

A scene should support:

- Single-module presentation.
- Multiple visual layers.
- Scaling.
- Cropping.
- Positioning.
- Alpha compositing.
- Visibility.
- Layer ordering.

Avoid introducing an overly complex scene graph before actual requirements justify it.

## 11.4. Scene lifecycle

Scenes must support:

- Creation.
- Configuration.
- Activation.
- Deactivation.
- Destruction.
- Serialization.
- Restoration.

---

# 12. Rendering Architecture

## 12.1. Rendering abstraction

Rendering must be independent of presentation.

A renderer produces a frame. A presentation backend displays it.

The runtime must not assume that a terminal is the only possible consumer.

## 12.2. Frame Provider interface

All rendering implementations must expose a common conceptual Frame Provider contract.

Initial providers:

1. Native CPU renderer.
2. Hydra WebGL renderer.

Future providers:

3. Native GPU renderer.
4. External renderer providers.

The final interface must define:

- Initialization.
- Configuration.
- Capabilities.
- Frame production.
- Frame dimensions.
- Pixel format.
- Color space.
- Alpha semantics.
- Sequence number.
- Presentation timestamp.
- Resource ownership.
- Frame lifetime.
- Error reporting.
- Shutdown.

## 12.3. Initial frame representation

Initial common representation:

**RGBA8**

Requirements:

- Width.
- Height.
- Pixel format.
- Color space.
- Alpha semantics.
- Sequence number.
- Timestamp.
- Buffer ownership and lifetime.

The frame interface should permit future pixel formats without making RGBA8 unnecessarily expensive or complicated.

## 12.4. Rendering pipeline

```text
FRAME PROVIDER
      |
      v
FRAME NORMALIZATION
      |
      v
COMPOSITION
      |
      v
FRAME ENCODING
      |
      v
PRESENTATION BACKEND
      |
      v
TERMINAL
```

Each stage must have explicit ownership and error behavior.

## 12.5. Native CPU renderer

The initial native renderer must work without a GPU.

It should support:

- Basic 2D primitives.
- Lines.
- Circles.
- Rectangles.
- Text where practical.
- Alpha blending.
- Basic transformations.
- Image composition.

Do not build an unnecessarily elaborate graphics framework before the first modules demonstrate its need.

## 12.6. GPU renderer

GPU support is a later architectural extension.

Investigate wgpu and WGSL.

Requirements:

- Optional GPU availability.
- CPU fallback.
- Explicit resource lifetime.
- Capability reporting.
- Measured performance improvements.

Avoid unnecessary GPU-to-CPU readback.

GPU rendering may ultimately be limited by terminal presentation requirements, so benchmark the complete pipeline rather than the GPU renderer in isolation.

---

# 13. Terminal Presentation Backend

## 13.1. Initial backend

Implement terminal presentation using the Kitty Graphics Protocol.

Primary targets:

- Ghostty.
- Kitty.

The backend must detect terminal capabilities where possible.

## 13.2. Responsibilities

- Terminal capability detection.
- Image transmission.
- Image identifier management.
- Image placement.
- Frame updates.
- Clearing.
- Resource cleanup.
- Terminal resize handling.
- Frame-rate management.
- Error handling.

## 13.3. Frame updates

The implementation should avoid unnecessary image retransmission where the protocol supports efficient updates.

Investigate:

- Image reuse.
- Image identifiers.
- Placement reuse.
- Transmission chunking.
- Compression options.
- Frame update overhead.
- Terminal-specific behavior.

Do not assume that terminal graphics are equivalent to a native GPU surface.

## 13.4. Compatibility

Test:

- Ghostty on Linux.
- Ghostty on macOS.
- Kitty.
- tmux configurations.
- Unsupported terminals.

tmux compatibility must be treated as a separate compatibility concern.

## 13.5. Presentation lifecycle

The backend must support:

- Open.
- Resize.
- Update.
- Clear.
- Close.
- Cleanup after failure.

Do not leave stale images or terminal resources after shutdown.

## 13.6. Fallback

If terminal graphics are unavailable:

- Report unsupported capabilities.
- Provide useful diagnostics.
- Avoid corrupting terminal output.
- Offer an appropriate fallback or clear explanation.

A text-only diagnostics mode should remain available.

---

# 14. Hydra Compatibility

## 14.1. Objective

Hydra compatibility is a major long-term goal.

Scyllium should execute existing Hydra visual programs without requiring users to rewrite them into a Scyllium-specific dialect.

## 14.2. Important distinction

Hydra is not simply a shader library.

It is a JavaScript live-coding environment with:

- Chainable APIs.
- WebGL shader generation.
- Multiple framebuffers.
- Texture sources.
- Feedback.
- Compositing.
- Time-dependent uniforms.
- External media integration.

Reimplementing Hydra's API and behavior would be unnecessarily expensive and likely introduce compatibility problems.

**Reuse the existing Hydra implementation wherever technically and legally possible.**

## 14.3. Execution subsystem

Implement Hydra as an isolated execution subsystem.

Responsibilities:

- JavaScript execution.
- Hydra initialization.
- WebGL context.
- Buffer management.
- Resource management.
- Frame capture.
- Error reporting.
- Lifecycle.
- Worker restart.

The subsystem must communicate with the core runtime through a defined boundary.

## 14.4. Execution environment investigation

Phase 0 must compare:

### Option A: Headless Chromium

Investigate:

- WebGL availability.
- Existing Hydra execution.
- Frame capture.
- Context stability.
- Resource usage.
- GPU availability.
- CPU fallback.
- Performance.

### Option B: Native JavaScript runtime

Investigate:

- JavaScript compatibility.
- WebGL implementation availability.
- Hydra API compatibility.
- Frame capture.
- Resource management.
- Cross-platform behavior.

### Decision

Do not select the permanent architecture until the feasibility tests are complete.

Document the evidence and trade-offs.

## 14.5. Compatibility levels

### Level 1: Hydra Core

Existing Hydra visual code executes without modification.

### Level 2: Strudel + Hydra

Support existing Strudel workflows involving:

- `initHydra()`.
- `H()`.

Validate actual compatibility with the current Strudel implementation.

### Level 3: Browser-specific features

Optional compatibility for:

- Camera input.
- Screen capture.
- WebRTC.
- Other browser-specific APIs.

These capabilities must be documented independently.

## 14.6. Security and isolation

The Hydra worker must have:

- Explicit lifecycle.
- Execution timeouts where practical.
- Restricted filesystem access by default.
- Network access disabled by default.
- Resource limits where practical.
- Crash detection.
- Restart behavior.
- Structured error reporting.

Do not claim that a process boundary alone provides a complete security sandbox.

## 14.7. Frame capture

Investigate:

- WebGL readback.
- Pixel format conversion.
- Frame capture overhead.
- GPU synchronization.
- Buffer reuse.
- Resolution scaling.

Frame capture performance must be measured independently and end-to-end.

---

# 15. Strudel Integration

## 15.1. Purpose

Strudel is the first creative environment integrated with Scyllium.

Its integration must not leak Strudel-specific implementation details into the core runtime.

## 15.2. Adapter responsibilities

The Strudel adapter must:

- Receive playback information.
- Receive musical events.
- Expose relevant pattern metadata.
- Translate Strudel-specific events.
- Supply musical time.
- Report playback state.
- Support synchronization.
- Handle connection lifecycle.

## 15.3. Runtime events

Live musical events must come from the actual Strudel playback runtime or scheduler.

Do not use the LSP as a substitute for playback events.

## 15.4. Language intelligence integration

The user's existing Strudel ecosystem contains several independent tools.

Scyllium should integrate with them through stable interfaces.

### Tree-sitter Strudel

Responsibilities:

- Syntax structure.
- Pattern boundaries.
- Source ranges.
- Syntax-aware context.

### Strudel LSP

Responsibilities:

- Semantic information.
- Language intelligence.
- Diagnostics.
- Symbol information where available.

### Strudel Formatter

Responsibilities:

- Source normalization where needed.
- Formatting-related integration if useful.

### Strudel Inspector

Responsibilities:

- Interactive inspection.
- Context-aware visualization requests.
- Navigation between source and visual output.

### Strudel Runtime

Responsibilities:

- Actual playback state.
- Musical events.
- Timing.
- Runtime information.

### Scyllium

Responsibilities:

- Visualization.
- Scheduling.
- Composition.
- Rendering.
- Presentation.

Avoid implementing another Strudel parser inside Scyllium.

Do not introduce direct internal dependencies between separate repositories when a public interface is sufficient.

## 15.5. Integration architecture

The initial Strudel adapter should run in the JavaScript environment where Strudel is available.

It should communicate with Scyllium through the versioned protocol.

The adapter must not require Neovim to be running.

---

# 16. Neovim Integration

## 16.1. Philosophy

Neovim is a client of Scyllium, not the runtime.

The plugin must remain lightweight.

## 16.2. Responsibilities

- Start and connect to Scyllium.
- Stop owned runtime processes.
- Reconnect.
- Send commands.
- Forward relevant context.
- Manage presentation windows.
- Handle terminal dimensions.
- Display diagnostics.
- Expose user commands.
- Handle user interaction.

## 16.3. Suggested command surface

Provisional commands:

```vim
:Scyllium open
:Scyllium close
:Scyllium toggle
:Scyllium status
:Scyllium modules
:Scyllium scenes
:Scyllium select
:Scyllium inspect
:Scyllium layout split
:Scyllium layout float
:Scyllium layout fullscreen
```

Final commands must be designed consistently with normal Neovim conventions.

## 16.4. Presentation layouts

Initially support:

- Split terminal.
- Floating terminal.
- Dedicated terminal buffer.
- Fullscreen-like terminal presentation.

The plugin must handle:

- Resizing.
- Focus.
- Closing.
- Reopening.
- Terminal lifecycle.
- Input forwarding where needed.

## 16.5. Context-aware inspection

A context-aware `inspect` operation should use existing Tree-sitter and LSP functionality.

Do not implement a second parser or duplicate semantic engine inside the Neovim integration.

---

# 17. Audio Analysis

## 17.1. Scope

Audio analysis is an important future capability, but should not be assumed to be available merely because Strudel emits musical events.

Musical event data and actual audio samples are different information sources.

## 17.2. Future audio provider

Design an independent audio input and analysis subsystem.

Potential capabilities:

- Audio input.
- Waveform.
- RMS.
- Peak.
- FFT.
- Frequency bands.
- Spectral centroid.
- Beat detection.
- Onset detection.

## 17.3. Transport

Do not send high-frequency raw audio samples through ordinary JSON-RPC messages.

Investigate an appropriate binary transport.

Possible approaches:

- Shared memory.
- Memory-mapped buffers.
- Dedicated streaming channels.

Select based on measured latency, throughput and implementation complexity.

## 17.4. Initial audio modules

Potential modules:

- Oscilloscope.
- Spectrum analyzer.
- Waveform display.
- Frequency-band visualization.

These modules must remain independent of Strudel-specific event structures.

---

# 18. Configuration

## 18.1. Configuration format

Use TOML for the engine's initial configuration.

Neovim-specific settings remain in Lua.

Do not create competing sources of truth.

## 18.2. Configuration categories

Potential categories:

```toml
[runtime]
log_level = "info"

[transport]
type = "unix_socket"

[rendering]
backend = "cpu"
max_fps = 30

[presentation]
backend = "kitty"

[hydra]
enabled = false

[performance]
adaptive_quality = true
```

This is illustrative. Final keys and schemas must be defined by the implementation.

## 18.3. Configuration requirements

- Explicit defaults.
- Validation.
- Useful errors.
- Versioning where necessary.
- Predictable precedence.
- Documentation.
- Migration strategy if formats evolve.

Never silently accept invalid configuration.

---

# 19. Performance and Resource Management

## 19.1. General requirements

The runtime must:

- Avoid blocking Neovim's main event loop.
- Process events asynchronously.
- Limit frame production.
- Use bounded queues.
- Avoid unnecessary allocations.
- Reuse buffers where appropriate.
- Release resources reliably.
- Avoid unnecessary rendering while inactive.
- Expose performance diagnostics.

## 19.2. Scheduling

Event processing and frame production must be independent.

A high event rate must not force an equally high frame rate.

The renderer should consume the most relevant available state.

## 19.3. Frame-rate management

Initial provisional target:

- Default: 30 FPS.
- Configurable maximum: 60 FPS.

These are initial design targets, not guaranteed performance requirements.

Validate them on reference hardware.

## 19.4. Adaptive quality

Future quality controls:

- Resolution scaling.
- Frame-rate reduction.
- Rendering suspension.
- Reduced update frequency.
- Module-specific quality settings.

Idle or hidden presentations should suspend unnecessary rendering.

## 19.5. Telemetry

Expose:

- Frame time.
- Frames per second.
- Dropped frames.
- Event processing time.
- Queue utilization.
- CPU usage.
- Memory usage.
- Renderer status.
- Worker status.
- Presentation latency where measurable.

## 19.6. Provisional performance targets

Initial hypotheses for measurement:

| Metric | Initial target |
|---|---:|
| Default frame rate | 30 FPS |
| Configurable maximum | 60 FPS |
| Local control request P95 | Under 5 ms |
| Event processing overhead P95 | Under 2 ms |
| Idle CPU usage | Near zero when inactive |

These are targets for investigation, not acceptance guarantees.

Define test hardware and measurement methodology before making performance claims.

---

# 20. Reliability and Failure Recovery

## 20.1. Core reliability

- Engine crashes must not crash Neovim.
- Worker crashes must not crash the engine.
- Client disconnections must be recoverable.
- Stale sockets must be handled.
- Resources must be cleaned up.
- Errors must be visible.
- Reconnection must be supported.

## 20.2. Failure scenarios

Test:

- Engine startup failure.
- Engine termination.
- Hydra worker crash.
- Invalid protocol messages.
- Client disconnection.
- Renderer failure.
- Terminal resize during rendering.
- Unsupported terminal capabilities.
- Resource exhaustion.
- Invalid module configuration.
- Shutdown during active rendering.

## 20.3. Recovery

Recovery behavior must be explicit.

Do not automatically restart indefinitely without limits or diagnostics.

Use bounded restart policies and report repeated failures.

---

# 21. Security

Although Scyllium is initially a local creative tool, it must not assume that all incoming code and messages are trustworthy.

Requirements:

- Restrict local socket permissions.
- Validate protocol messages.
- Validate configuration.
- Avoid arbitrary shell execution.
- Avoid unnecessary filesystem access.
- Keep network services disabled by default.
- Isolate external execution environments.
- Review dependencies.
- Avoid exposing debug interfaces unintentionally.

Hydra code is executable JavaScript. Treat it as untrusted when its origin is not trusted.

The security model must be documented.

---

# 22. Testing Strategy

## 22.1. Unit tests

Each subsystem must have independent unit tests.

Priority areas:

- Protocol serialization.
- Protocol validation.
- Event ordering.
- Queue behavior.
- Timeline calculations.
- Scheduler behavior.
- Module lifecycle.
- Scene management.
- Frame metadata.
- Composition.
- Configuration validation.

## 22.2. Integration tests

Test complete component interactions:

- Client to engine.
- Engine to module.
- Event system to module.
- Frame provider to compositor.
- Compositor to terminal backend.
- Engine to Hydra worker.
- Strudel adapter to engine.

## 22.3. Compatibility tests

Maintain compatibility tests for:

- Ghostty.
- Kitty.
- Linux.
- macOS.
- Hydra execution.
- Strudel Hydra workflows.

## 22.4. Performance tests

Benchmark:

- IPC latency.
- Event throughput.
- Event processing overhead.
- CPU rasterization.
- Frame composition.
- Terminal transmission.
- Hydra frame capture.
- End-to-end presentation.

Record:

- Hardware.
- Operating system.
- Runtime version.
- Compiler version.
- Build configuration.
- Resolution.
- Frame rate.
- Test workload.

## 22.5. Headless tests

The engine must support automated tests without requiring an interactive terminal.

Headless mode should allow:

- Runtime startup.
- Module activation.
- Event injection.
- Timeline tests.
- Frame generation.
- Frame validation.
- Performance measurements.

---

# 23. Documentation

The project must maintain:

- Architecture documentation.
- Protocol documentation.
- Module development guide.
- Scene documentation.
- Renderer documentation.
- Neovim integration guide.
- Strudel integration guide.
- Hydra compatibility guide.
- Installation guide.
- Configuration reference.
- Troubleshooting guide.
- Performance methodology.
- Security model.
- License and attribution documentation.

Documentation must distinguish implemented functionality from planned functionality.

Do not document hypothetical features as already supported.

---

# 24. Licensing and Open-Source Governance

## 24.1. Project license

The project owner must explicitly choose and approve the project's license before publication.

Do not assume a license.

Investigate suitable licenses according to the intended goals:

- Community contributions.
- Commercial use.
- Redistribution.
- Plugin ecosystem.
- Dependency compatibility.

## 24.2. Third-party licenses

Before integrating or redistributing external projects:

- Identify the license.
- Review redistribution obligations.
- Review attribution requirements.
- Review dependency licenses.
- Record notices.
- Check compatibility with the selected project license.

Pay particular attention to Hydra and Strudel-related packages.

## 24.3. Trademark policy

The open-source software license does not automatically grant rights to the Scyllium name or logo.

Maintain separate project branding and trademark guidance.

Do not imply affiliation with ScyllaDB or other unrelated projects.

---

# 25. Repository Organization

Proposed monorepo structure:

```text
scyllium/
├── AGENTS.md
├── SPEC.md
├── README.md
├── LICENSE
├── Cargo.toml
├── crates/
│   ├── scyllium-core/
│   ├── scyllium-protocol/
│   ├── scyllium-timeline/
│   ├── scyllium-events/
│   ├── scyllium-modules/
│   ├── scyllium-scenes/
│   ├── scyllium-render/
│   ├── scyllium-render-cpu/
│   ├── scyllium-render-terminal/
│   ├── scyllium-render-wgpu/
│   └── scyllium-cli/
├── integrations/
│   ├── neovim/
│   ├── strudel/
│   └── hydra/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── compatibility/
│   └── performance/
├── examples/
├── docs/
│   ├── architecture/
│   ├── protocol/
│   ├── modules/
│   ├── integrations/
│   └── development/
└── scripts/
```

This is a proposed logical organization, not a requirement to create every directory immediately.

Do not create empty crates or placeholder abstractions merely to match the diagram.

The implementation should introduce components when their responsibilities and interfaces are sufficiently understood.

---

# 26. Implementation Roadmap

The implementation must follow explicit phases.

Each phase must have:

- Objectives.
- Deliverables.
- Acceptance criteria.
- Tests.
- Documented decisions.
- Known limitations.

Do not skip feasibility gates.

## Phase 0 — Technical Feasibility

**Purpose:** Validate the most important architectural assumptions before committing to the full implementation.

### 0.1. Terminal graphics

Investigate:

- Kitty Graphics Protocol.
- Ghostty support.
- Kitty support.
- Image transmission.
- Continuous updates.
- Image reuse.
- Placement.
- Clearing.
- Resize behavior.
- tmux compatibility.

Build a small independent prototype.

### 0.2. CPU rasterization

Validate:

- RGBA8 generation.
- Frame buffer management.
- Continuous frame generation.
- Memory usage.
- Presentation overhead.

### 0.3. Hydra compatibility

Validate:

- Headless Chromium WebGL.
- Existing Hydra execution.
- Hydra API behavior.
- Frame capture.
- GPU readback.
- CPU fallback.
- Strudel `initHydra()`.
- Strudel `H()`.

Compare possible JavaScript execution environments.

### 0.4. Performance

Measure:

- Frame production.
- Frame transfer.
- Terminal presentation.
- Hydra frame capture.
- End-to-end latency.
- CPU and memory usage.

### Deliverables

- Feasibility report.
- Terminal graphics prototype.
- CPU rendering prototype.
- Hydra execution prototype.
- Strudel Hydra compatibility report.
- Performance baseline.
- Dependency and license investigation.
- Updated architecture decisions.

### Acceptance criteria

The implementation must demonstrate that the critical rendering and Hydra integration assumptions are technically viable.

If an assumption fails, document alternatives and revise the architecture before continuing.

**Do not begin the full engine implementation before this phase is evaluated.**

---

## Phase 1 — Core Runtime

Implement:

- Rust project foundation.
- Runtime lifecycle.
- Configuration.
- Logging.
- JSON-RPC protocol.
- Unix socket transport.
- Protocol versioning.
- Capability negotiation.
- Process supervision foundations.
- Headless operation.
- Initial diagnostics.

### Acceptance criteria

- Engine starts independently.
- Client can connect.
- Client can query status.
- Client can issue lifecycle requests.
- Invalid messages produce explicit errors.
- Disconnection is handled safely.
- Tests run without an interactive terminal.

---

## Phase 2 — Timeline and Event Infrastructure

Implement:

- Monotonic runtime clock.
- Musical time model.
- Presentation time model.
- Event normalization.
- Event subscriptions.
- Bounded queues.
- Delivery semantics.
- Backpressure.
- Event diagnostics.

### Acceptance criteria

- Events are processed independently of frame rate.
- Event ordering is tested.
- Latest-value channels behave correctly.
- Queues remain bounded.
- Subscription cleanup works.
- Timeline behavior is deterministic in tests.

---

## Phase 3 — Rendering and Terminal Presentation

Implement:

- Frame Provider interface.
- RGBA8 frame representation.
- Native CPU renderer.
- Basic composition.
- Frame lifecycle.
- Kitty Graphics Protocol backend.
- Terminal capability detection.
- Image management.
- Frame-rate management.
- Cleanup.

### Acceptance criteria

- Native visual output is generated without a GPU.
- Frames are presented in Ghostty and Kitty.
- Resize and cleanup work.
- Unsupported terminals fail gracefully.
- Performance can be measured independently.

---

## Phase 4 — Neovim Integration

Implement:

- Lua client.
- Engine discovery.
- Engine startup.
- Connection and reconnection.
- Process ownership.
- Commands.
- Keymaps.
- Split presentation.
- Floating presentation.
- Resize handling.
- Status and error reporting.

### Acceptance criteria

- Neovim can start and connect to Scyllium.
- Existing instances can be reused.
- Disconnects do not crash Neovim.
- Presentation can be opened and closed.
- The runtime remains independently usable.

---

## Phase 5 — Native Visualization Framework

Implement:

- Module registry.
- Module descriptors.
- Lifecycle.
- Parameter configuration.
- Scene system.
- Composition.
- Animation scheduler.
- Module subscriptions.

Initial modules:

1. Pattern Timeline.
2. Mini-Notation Explorer.
3. Cycle Viewer.
4. Event Monitor.

### Acceptance criteria

- Modules can be discovered.
- Modules can be configured.
- Modules can subscribe to events.
- Multiple modules can coexist in a scene.
- Resources are released on deactivation.
- Headless module tests work.

---

## Phase 6 — Strudel Integration

Implement:

- TypeScript adapter.
- Playback state.
- Pattern metadata.
- Event normalization.
- Musical time synchronization.
- Cycle updates.
- Source context integration.
- Runtime connection lifecycle.

Integrate with the existing Strudel language tooling through public interfaces.

### Acceptance criteria

- Playback events reach Scyllium.
- Musical time remains coherent.
- Event visualization responds to actual playback.
- The core engine has no dependency on Strudel internals.
- The adapter can disconnect and reconnect safely.

---

## Phase 7 — Hydra Compatibility

Implement:

- Hydra execution worker.
- Worker lifecycle.
- JavaScript execution.
- WebGL environment.
- Hydra initialization.
- Buffer management.
- Frame capture.
- Error handling.
- Worker restart.
- Strudel Hydra compatibility.

### Acceptance criteria

- Existing Hydra examples execute without rewriting.
- Frames reach the common Frame Provider pipeline.
- Worker failures do not crash the engine.
- Existing Strudel Hydra workflows are validated.
- Compatibility limitations are documented.

---

## Phase 8 — Advanced Visualization

Investigate and implement as justified:

- Audio input.
- FFT.
- Waveform.
- Oscilloscope.
- GPU rendering.
- WGSL shaders.
- Particle systems.
- Procedural geometry.
- Additional native modules.
- Adaptive quality.

### Acceptance criteria

Every feature must have measurable performance, documented resource requirements and automated tests.

---

## Phase 9 — Ecosystem Expansion

Future capabilities:

- External client SDK.
- Third-party module interface.
- Additional terminal backends.
- Other editors.
- Standalone clients.
- External audio applications.
- Additional creative coding environments.
- Distribution packages.
- Installation tooling.
- Public compatibility suite.

Do not implement a third-party plugin marketplace or package manager unless a concrete ecosystem requirement emerges.

---

# 27. Acceptance Criteria for the Complete System

The complete architecture is considered implemented when:

1. Scyllium runs independently of Neovim.
2. The runtime exposes a versioned communication protocol.
3. Multiple clients can connect according to the documented ownership model.
4. The timeline supports runtime and musical time.
5. Event processing is independent of rendering.
6. Queues and frame buffers are bounded.
7. Native CPU rendering works without GPU dependencies.
8. Terminal presentation works on the supported terminal targets.
9. Modules can be discovered, configured and activated.
10. Scenes support multiple visual layers.
11. Neovim integration remains lightweight.
12. Strudel playback events reach the runtime.
13. Hydra executes through an isolated compatibility subsystem.
14. Worker failures are recoverable.
15. Audio analysis can be integrated without changing the core event architecture.
16. Headless testing is supported.
17. Diagnostics and performance telemetry are available.
18. Security and resource-management behavior is documented.
19. Dependencies and licenses are audited.
20. All implemented features have appropriate automated tests.

These criteria describe the intended long-term system, not the requirements for the first prototype.

---

# 28. Instructions for OpenCode

## 28.1. Role

Act as the technical architect and implementation engineer responsible for turning this specification into a maintainable, tested system.

Do not treat this document as permission to implement every phase immediately.

## 28.2. Initial task

Before modifying the repository:

1. Inspect the repository and existing files.
2. Read the applicable `AGENTS.md`.
3. Understand the available development environment.
4. Identify existing implementation work.
5. Compare the repository against this specification.
6. Identify architectural ambiguities.
7. Identify dependencies and technical risks.
8. Produce a phased implementation plan.
9. Identify the first feasibility experiments.
10. Report assumptions, facts, recommendations and uncertainties separately.

Do not overwrite existing work without understanding its purpose.

## 28.3. Architecture decisions

When a decision is not sufficiently defined:

- Investigate viable alternatives.
- Prefer the simplest maintainable solution.
- Explain the trade-offs.
- Document the decision.
- Avoid speculative abstraction.
- Ask for approval when a decision materially changes the project's direction.

Maintain an Architecture Decision Record (ADR) for significant decisions.

Suggested location:

```text
docs/architecture/decisions/
```

## 28.4. Implementation discipline

- Implement one phase at a time.
- Do not silently skip acceptance criteria.
- Add tests alongside functionality.
- Keep interfaces explicit.
- Avoid unnecessary dependencies.
- Avoid unrelated modifications.
- Avoid premature optimization.
- Do not swallow errors.
- Keep documentation synchronized with implementation.
- Distinguish implemented features from planned features.

## 28.5. Approval requirements

Follow the global engineering permission model.

Obtain explicit approval before:

- Installing software or dependencies.
- Running commands requiring `sudo`.
- Deleting files or directories.
- Executing untrusted scripts or plugins for the first time.
- Performing database migrations.
- Running any modifying Git command.
- Publishing packages.
- Creating public releases.
- Committing changes.

Read-only Git operations are permitted.

Do not commit unless explicitly requested.

## 28.6. First deliverable

The first deliverable is **Phase 0: Technical Feasibility**.

Do not begin by generating the entire repository structure.

Investigate the highest-risk assumptions first, build minimal prototypes where appropriate, benchmark them, and produce a feasibility report.

The report must include:

- Terminal graphics findings.
- Ghostty and Kitty compatibility.
- CPU rendering findings.
- Hydra execution findings.
- Strudel Hydra compatibility.
- Frame capture performance.
- Candidate dependency analysis.
- License findings.
- Architectural recommendations.
- Risks and unresolved questions.
- A revised implementation plan.

Only after reviewing the feasibility results should the full implementation proceed.

---

# 29. Final Architectural Direction

Scyllium should be developed as an independent visualization runtime with a stable core and replaceable integrations.

The long-term architecture should allow:

- Strudel to provide musical events.
- Hydra to provide shader-based visuals.
- Native modules to provide structured visualizations.
- Audio systems to provide signal data.
- Neovim to provide an interface.
- Other clients to use the same runtime.
- Multiple presentation backends to consume rendered frames.

No individual integration should define the architecture.

The most important long-term design decision is maintaining a clear separation between:

**Creative input → Runtime → Visualization → Rendering → Presentation**

This separation is the foundation that allows Scyllium to evolve into a broader creative visualization ecosystem without becoming tied to one language, editor, graphics environment or terminal.
