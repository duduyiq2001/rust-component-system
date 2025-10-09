# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a real-time component model system implemented in Rust, designed for building distributed systems with thread-safe inter-component communication. The system provides a CAmkES-like component architecture with DataPorts for data streaming and ProcedureCalls for RPC-style communication.

## Architecture

The project is structured as a Rust workspace with three main parts:

### Core Library (`core/`)
- **Components**: `BasicComponent`, `ActiveComponent`, `PassiveComponent` - base traits for system components
- **Connectors**: 
  - `DataPort` - Single-writer/multi-reader shared memory communication with RwLock + AtomicBool
  - `MultiSlotPort` - MPSC-based queued dataport for procedural calls
  - `ProcedureCall` - RPC abstraction with `StubManager` (client) and `ClientHandler` (server)
- **Deployers**: Different execution strategies (`SingleThreadDeployer`, `MultiThreadDeployer`, `AsyncSingleThreadDeployer`)
- **Context**: Component initialization and lifecycle management

### CLI Tool (`cli/`)
- Code generation tool for creating component scaffolding
- Uses `syn` for AST manipulation and template-based generation

### Examples (`examples/`)
- `flight_sys_single_thread` - Complete flight control system demonstration
- `flight_sys_multi_thread` - Multi-threaded version of the flight system
- `flight_sys_single_thread_skeleton` - Template project structure
- `cli_artifacts` - Generated code examples

## Development Commands

### Building
```bash
# Build entire workspace
cargo build

# Build specific package
cargo build -p component_core
cargo build -p flight_sys_single_thread

# Release build
cargo build --release
```

### Testing
```bash
# Run all tests
cargo test

# Test specific package
cargo test -p component_core

# Run specific test
cargo test test_name
```

### Running Examples
```bash
# Single-threaded flight system
cargo run -p flight_sys_single_thread

# Multi-threaded flight system  
cargo run -p flight_sys_multi_thread

# CLI tool
cargo run -p cli
```

## Key Design Patterns

### Component Communication
- **DataPorts**: Use `DataPort<T>::new()` → `.writer()` and `.reader()` for data streaming
- **ProcedureCalls**: Implement `CallArgs` and `ReturnArgs` traits, use `StubManager` and `ClientHandler`
- **Thread Safety**: All communication primitives are designed for multi-threaded deployment

### Component Lifecycle
- Components implement `BasicComponent` trait
- Use Context objects for initialization parameters
- Deploy with appropriate deployer based on threading model

### Naming Conventions
- Connection naming: `{instance_name}_{connector_name}`
- Component files: `{ComponentName}.rs` with matching module structure
- Interface definitions: `{ComponentName}InterfaceCallArgs` and `{ComponentName}InterfaceResultArgs`

## Current Development Status
- Core component model and communication primitives: Complete
- Single-threaded and multi-threaded deployment: Complete  
- Async deployment support: Complete
- CLI code generation: In progress
- Queued DataPort implementation: In progress
- Error handling standardization: Planned (switching to `Result<_, CposError>`)

## Memory Bank

This section stores technical context so Claude can reference back to it.

- 2025-09-10: Linux high-resolution timer APIs for precise component execution: `clock_gettime(CLOCK_MONOTONIC)` for nanosecond timing, `timerfd_create()` for periodic events, POSIX `timer_create()` with signals. Rust needs `libc` bindings since `std::thread::sleep()` has ~1-15ms limitations. Context-based period configuration can achieve better precision than simple thread sleep loops through drift compensation and sophisticated timing mechanisms.
- 2025-09-10: Thread pool approach for component execution subthreads: Use `mpsc::channel()` to send component pointers to a worker thread pool instead of spawning individual subthreads. This prevents thread accumulation and provides better resource management: `let (tx, rx) = mpsc::channel(); thread::spawn(move || { while let Ok(component_ptr) = rx.recv() { unsafe { (*component_ptr).run(); } } });` Then send work via `tx.send(component_ptr).unwrap();` in the timing loop.
- 2025-09-10: Priority inheritance for ProcedureCalls: When component A calls component B via ProcedureCall, component B should inherit A's priority to prevent priority inversion. Implement using thread priority manipulation in StubManager/ClientHandler.
- 2025-09-10: Schedulability analysis for RMS: Add verification to check if task set is feasible under Rate Monotonic Scheduling using utilization bound test: sum of (execution_time/period) ≤ n(2^(1/n) - 1) where n is number of tasks. Should warn if task set may not be schedulable.
- 2025-09-10: Async component dual-period execution options: Option A (Independent) - deploy part1 and part2 as completely separate threads with their own periods and priorities, requires careful data sharing. Option B (Coordinated) - single thread coordinates both parts, simpler but may cause timing interference. Chose Option A for maximum scheduling flexibility.
- 2025-09-16: Git repository root is at /home/deandu/CPOS/, not in the src/cpos-component subdirectory. The .gitignore file should be at /home/deandu/CPOS/.gitignore, and Claude Code local settings (.claude/) should be excluded there.