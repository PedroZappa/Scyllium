# AGENTS.md — Scyllium

## 1. Project Identity

Scyllium is an open-source, editor-independent, real-time visualization runtime for creative systems.

Its purpose is to provide reusable visualization infrastructure for live coding, generative graphics, music applications, audio systems and interactive installations.

Strudel is the first integration target, not the architectural foundation.

The project must remain independent of:
- Any particular editor.
- Any particular programming language.
- Any particular live-coding environment.
- Any particular rendering implementation.
- Any particular presentation backend.

The long-term objective is an extensible visualization ecosystem built around a stable, maintainable core.

Refer to `SPEC.md` as the primary source of product requirements and architectural direction.

---

## 2. Source of Truth and Documentation

Use the following documentation hierarchy:

| Document | Responsibility |
|---|---|
| `AGENTS.md` | Engineering rules and development behavior |
| `SPEC.md` | Product requirements and intended architecture |
| `README.md` | Project introduction and user-facing documentation |
| Architecture Decision Records | Significant technical decisions and their rationale |
| Module documentation | Individual subsystem contracts and implementation details |

### Rules

- Never treat planned functionality as implemented functionality.
- Keep documentation consistent with the actual codebase.
- Do not silently change requirements in `SPEC.md`.
- Document material deviations from the specification.
- Resolve contradictions explicitly rather than choosing whichever instruction is more convenient.
- Do not duplicate extensive specifications across documentation files.
- Keep documentation concise, accurate and maintainable.

If implementation evidence demonstrates that a specification decision is technically unsound, document the evidence and propose a revision rather than silently working around it.

---

## 3. Engineering Philosophy

Apply the global engineering standards to this project.

Additional Scyllium-specific priorities:

1. Architectural independence.
2. Maintainability.
3. Predictable runtime behavior.
4. Explicit ownership and lifecycle.
5. Stable subsystem boundaries.
6. Efficient resource utilization.
7. Testability.
8. Cross-platform compatibility.
9. Extensibility without unnecessary abstraction.

Prefer the simplest implementation that satisfies the actual requirements.

Do not introduce complexity merely because it might become useful in a hypothetical future version.

Design for extensibility at established boundaries, but implement functionality only when justified.

---

## 4. Architecture Invariants

The following principles are fundamental to Scyllium and must not be violated without an explicitly documented architectural decision.

### 4.1. Runtime independence

The Scyllium Engine must remain independent of Neovim, Strudel and other clients.

- No editor-specific logic in the core.
- No Strudel-specific assumptions in generic runtime components.
- No terminal-specific assumptions in visualization modules.
- No mandatory browser dependency for native visualization.
- No requirement for a particular integration to be running.

### 4.2. Separation of concerns

Maintain explicit boundaries between:

1. Integration adapters.
2. Communication and transport.
3. Runtime orchestration.
4. Timeline and event infrastructure.
5. Visualization modules and scenes.
6. Rendering providers.
7. Composition.
8. Presentation backends.

Avoid circular dependencies and hidden cross-layer coupling.

### 4.3. Rendering independence

A Frame Provider produces frames.

A compositor combines visual output.

A Presentation Backend displays the resulting frames.

Do not combine these responsibilities into a single abstraction.

### 4.4. Integration independence

External environments must communicate through defined interfaces.

The core must not depend on the internal implementation details of Strudel, Hydra or Neovim.

### 4.5. Failure isolation

A failure in an integration, renderer or external worker must not unnecessarily compromise the core runtime.

External execution environments must have explicit lifecycle and recovery behavior.

---

## 5. Technology and Language Guidelines

### 5.1. Rust core

Rust is the primary implementation language.

Use stable Rust unless an explicit technical justification supports another toolchain.

Prioritize:

- Clear ownership.
- Explicit error handling.
- Appropriate type safety.
- Small and cohesive modules.
- Well-defined public interfaces.
- Predictable resource lifetimes.
- Cross-platform behavior.

Avoid:
- Unnecessary trait hierarchies.
- Generic abstractions without multiple justified implementations.
- Excessive use of dynamic dispatch.
- Global mutable state.
- Unnecessary unsafe code.
- Complex async architectures where synchronous execution is sufficient.

Use asynchronous execution where it provides concrete benefits, particularly for IPC, independent workers and background operations.

Do not make every subsystem asynchronous by default.

### 5.2. Lua integrations

Lua code belongs in editor-specific integration directories.

Keep Neovim code focused on:
- Client communication.
- User interaction.
- Process supervision.
- Presentation management.
- Context forwarding.

Do not implement visualization algorithms in Lua.

### 5.3. TypeScript and JavaScript integrations

JavaScript and TypeScript belong in external integration environments, particularly Strudel and Hydra.

Keep their responsibilities explicit.

Do not allow JavaScript-specific data structures or assumptions to leak into the Rust core protocol.

### 5.4. Cross-platform support

Linux and macOS are first-class targets.

Avoid unnecessary platform-specific implementations.

When platform-specific functionality is unavoidable:
- Isolate it.
- Document its purpose.
- Define fallback behavior where appropriate.
- Test supported platforms independently.

Windows remains a future compatibility target.

---

## 6. Real-Time and Performance Engineering

Real-time behavior is a core architectural concern, not a later optimization task.

### 6.1. Scheduling

- Event processing and rendering must remain independent.
- Musical event frequency must not dictate frame frequency.
- Use monotonic time for runtime scheduling.
- Keep musical time separate from runtime time.
- Avoid blocking operations in time-sensitive paths.

### 6.2. Memory and resource management

- Use bounded queues.
- Avoid unbounded frame accumulation.
- Reuse buffers where justified.
- Make resource ownership explicit.
- Release resources during shutdown and deactivation.
- Avoid unnecessary frame copies.
- Avoid unnecessary allocations in frequently executed paths.

### 6.3. Backpressure

Define delivery behavior for each communication path.

Do not use one queueing policy for all event categories.

Obsolete frame updates may be discarded when a newer frame makes them irrelevant.

Reliable event categories must not be silently discarded.

### 6.4. Performance optimization

Do not optimize based on intuition alone.

Before introducing a performance optimization:
1. Identify the bottleneck.
2. Measure the existing behavior.
3. Explain the expected improvement.
4. Implement the smallest justified change.
5. Benchmark the result.
6. Check for regressions.

Preserve reproducible benchmark configurations.

Never sacrifice correctness or lifecycle safety for speculative performance gains.

---

## 7. Communication and Protocol Rules

The initial communication architecture uses JSON-RPC 2.0 over local IPC.

Maintain strict separation between:
- Protocol definitions.
- Transport implementation.
- Runtime operations.
- Integration-specific adapters.

### Requirements

- Validate incoming messages.
- Use explicit error responses.
- Maintain protocol version information.
- Document public methods and schemas.
- Handle disconnections.
- Handle malformed messages.
- Avoid exposing internal implementation details unnecessarily.
- Preserve backward compatibility where practical.

Protocol changes must be reviewed for compatibility with existing clients.

Breaking changes require an explicit versioning decision.

Do not introduce a second communication protocol without a documented architectural justification.

High-frequency binary data must use a transport appropriate to its throughput and latency requirements rather than being forced through ordinary JSON-RPC.

---

## 8. Module and Extension Architecture

Visualization modules must be cohesive and independent.

Each module must have:
- A clear responsibility.
- Explicit inputs.
- Explicit configuration.
- Defined lifecycle.
- Resource ownership.
- Error behavior.
- Relevant tests.

Modules should subscribe only to the information they require.

Avoid direct dependencies between unrelated visualization modules.

External execution environments must use defined provider or adapter boundaries.

Do not implement a general-purpose plugin marketplace, package manager or dynamic extension installation system without explicit requirements.

Third-party extension support should influence interface design only where it provides a concrete benefit.

---

## 9. External Execution Environments

Hydra and future external execution systems must be treated as independently managed subsystems.

### Requirements

- Explicit process lifecycle.
- Defined communication contracts.
- Error reporting.
- Resource cleanup.
- Timeout behavior where practical.
- Crash detection.
- Controlled restart behavior.
- Isolation from the core runtime.

Prefer reusing established external implementations over recreating their functionality.

Do not reimplement Hydra's API or create an incompatible Scyllium-specific Hydra dialect.

Before integrating external software:
- Investigate its license.
- Review transitive dependencies.
- Verify compatibility.
- Assess maintenance status.
- Document limitations.

Never assume that a process boundary provides complete security isolation.

---

## 10. Dependency Management

Dependencies must be justified.

Before adding a dependency, investigate:

- Whether existing dependencies already solve the problem.
- Whether the standard library is sufficient.
- Maintenance activity.
- License.
- Platform compatibility.
- Performance implications.
- Security considerations.
- Dependency tree impact.

Prefer mature, well-maintained dependencies.

Avoid introducing large frameworks to solve small problems.

Do not install or add dependencies without the approval required by the global permission model.

Keep dependency versions reproducible.

---

## 11. Error Handling and Observability

Errors must be explicit, meaningful and actionable.

Never silently swallow errors.

Do not use generic fallback behavior that conceals the underlying failure.

Distinguish between:
- User input errors.
- Configuration errors.
- Protocol errors.
- Runtime errors.
- Resource errors.
- Integration errors.
- Renderer errors.
- External worker failures.

Where appropriate, errors should include:
- Component.
- Operation.
- Error category.
- Human-readable explanation.
- Recovery guidance.
- Relevant context.

Logging should be structured and configurable.

Avoid excessive logging in performance-sensitive paths.

Diagnostics must help distinguish between runtime, integration, rendering and presentation failures.

---

## 12. Testing Requirements

Tests are part of implementation, not an optional final step.

### 12.1. Unit tests

Test individual components and their contracts.

Prioritize:
- Timeline calculations.
- Event normalization.
- Event ordering.
- Queue behavior.
- Lifecycle transitions.
- Protocol validation.
- Configuration validation.
- Frame management.
- Composition.
- Resource cleanup.

### 12.2. Integration tests

Test interactions between subsystem boundaries.

Examples:
- Client and engine.
- Engine and event system.
- Event system and modules.
- Frame Provider and compositor.
- Compositor and presentation backend.
- Engine and Hydra worker.
- Strudel adapter and engine.

### 12.3. Regression tests

Every corrected bug should have a regression test when practical.

### 12.4. Performance tests

Performance-sensitive components must have measurable benchmarks.

Do not introduce arbitrary performance thresholds without a measurement methodology and reference environment.

### 12.5. Test quality

- Tests must be deterministic where practical.
- Avoid unnecessary external services.
- Avoid relying on developer-specific machine configuration.
- Use mocks only when they preserve the relevant behavior.
- Do not test implementation details unnecessarily.
- Test failure paths, not just successful execution.

---

## 13. Development Workflow

Work incrementally.

Before implementing a task:

1. Inspect the relevant subsystem.
2. Understand existing architecture.
3. Identify the appropriate ownership boundary.
4. Identify affected interfaces.
5. Identify testing requirements.
6. Check whether the task belongs to the current implementation phase.

During implementation:

1. Make focused changes.
2. Preserve existing behavior unless a change is required.
3. Keep abstractions cohesive.
4. Add or update tests.
5. Update relevant documentation.
6. Run appropriate validation.

After implementation:

1. Review the diff.
2. Run relevant tests.
3. Run formatting and linting.
4. Check for unrelated changes.
5. Report results.
6. Identify remaining limitations.

Do not claim a test passed unless it was actually executed successfully.

If a test cannot be executed, explain why.

---

## 14. Architecture Decision Records

Significant technical decisions must be documented.

Use:

`docs/architecture/decisions/`

An ADR should include:

- Title.
- Status.
- Context.
- Problem.
- Considered alternatives.
- Decision.
- Rationale.
- Consequences.
- Known limitations.

Examples of decisions requiring an ADR:

- IPC transport.
- Hydra execution environment.
- Frame Provider interface.
- Rendering architecture.
- Scene composition model.
- Clock synchronization.
- Binary audio transport.
- Terminal presentation strategy.
- Cross-platform process management.

Do not create ADRs for trivial implementation details.

Before changing an accepted architectural decision, inspect relevant ADRs and document the new decision.

---

## 15. Implementation Phases

Follow the phased roadmap in `SPEC.md`.

The initial implementation must begin with Phase 0: Technical Feasibility.

Do not skip feasibility work and immediately scaffold the complete architecture.

The current implementation phase must be explicit.

Before starting a new phase:
- Verify the previous phase's acceptance criteria.
- Review outstanding issues.
- Document deviations.
- Confirm dependencies between phases.

Do not implement planned future features merely because their names appear in the specification.

The implementation should reflect demonstrated requirements and validated architectural decisions.

---

## 16. Security and Trust Boundaries

Treat external code and input as potentially untrusted.

Requirements:
- Validate IPC input.
- Restrict local socket permissions.
- Avoid arbitrary shell execution.
- Avoid unnecessary filesystem access.
- Keep network services disabled by default.
- Review third-party dependencies.
- Isolate external execution environments.
- Report security limitations honestly.

Never weaken security boundaries merely to make integration easier without documenting the implications and obtaining approval where required.

---

## 17. Open-Source Quality

Scyllium is intended to be a public open-source project.

Maintain:
- Clear installation instructions.
- Reproducible builds.
- Dependency attribution.
- License compliance.
- Contribution documentation.
- Architecture documentation.
- User-facing troubleshooting.
- Explicit compatibility information.

Do not publish packages, releases or public artifacts without explicit authorization.

Do not assume the project license or trademark permissions.

Keep product licensing and project branding as separate concerns.

---

## 18. Scope Control

Avoid feature creep.

When proposing a new feature, identify:

- The problem it solves.
- Its intended users.
- Its architectural location.
- Its dependencies.
- Its resource implications.
- Its testing requirements.
- Whether it belongs in the current phase.

Do not introduce features merely because they are technically interesting.

Prefer completing existing architectural responsibilities over expanding the scope prematurely.

---

## 19. Reporting and Communication

For substantial tasks, report:

### Summary
What was implemented or investigated.

### Architecture
Where the changes belong and why.

### Decisions
Important decisions and alternatives considered.

### Validation
Tests, benchmarks and checks actually performed.

### Limitations
Known problems, incomplete work and uncertainty.

### Next steps
The most appropriate next implementation task.

Clearly distinguish:
- Verified facts.
- Assumptions.
- Recommendations.
- Unresolved questions.

Do not exaggerate implementation completeness or performance results.

---

## 20. First Assignment

When beginning work in a new Scyllium repository:

**Do not immediately implement the complete specification.**

Start by:

1. Reading `SPEC.md`.
2. Inspecting the repository.
3. Reviewing the available development environment.
4. Identifying the current implementation state.
5. Auditing the highest-risk architectural assumptions.
6. Preparing the Phase 0 feasibility plan.
7. Identifying required prototypes and benchmarks.
8. Producing a feasibility report.

The first objective is to validate the architecture, not to maximize the amount of generated code.

Only proceed to the full implementation after the feasibility findings have been reviewed.

---

# Final Principle

Build Scyllium as a dependable creative runtime, not as a collection of loosely connected visual features.

Keep the core small, the boundaries explicit, the integrations replaceable and the implementation measurable.

**Architect for independence. Implement incrementally. Validate continuously.**
