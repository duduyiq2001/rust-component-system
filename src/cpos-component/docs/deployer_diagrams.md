# CPOS Deployment Strategies - Mermaid Diagrams

This document contains Mermaid diagrams for all deployment strategies in the CPOS framework.

---

## Overview: Five Deployment Strategies

```mermaid
flowchart TB
    subgraph Deployers["CPOS Deployment Strategies"]
        subgraph Simple["Simple"]
            ST["SingleThread<br/>Deployer"]
            AST["AsyncSingleThread<br/>Deployer"]
        end

        subgraph Multi["Multi-Threaded"]
            MT["MultiThread<br/>Deployer"]
            PMT["PreciseMultithread<br/>Deployer"]
            SPMT["ScheduledPrecise<br/>Deployer"]
        end
    end

    ST -->|"+ async"| AST
    AST -->|"+ threads"| MT
    MT -->|"+ precision"| PMT
    PMT -->|"+ RMS"| SPMT

    style ST fill:#4CAF50,color:#fff
    style AST fill:#8BC34A,color:#fff
    style MT fill:#2196F3,color:#fff
    style PMT fill:#FF9800,color:#fff
    style SPMT fill:#9C27B0,color:#fff
```

---

# 1. SingleThreadDeployer

## 1.1 Architecture

```mermaid
flowchart TB
    subgraph STD["SingleThreadDeployer"]
        VEC["components: Vec&lt;Box&lt;dyn ActiveComponent&gt;&gt;"]
    end

    subgraph Thread["Single Thread"]
        LOOP["Infinite Loop"]
        C1["Component 1<br/>run()"]
        C2["Component 2<br/>run()"]
        C3["Component 3<br/>run()"]
        CN["Component N<br/>run()"]
    end

    STD --> Thread
    LOOP --> C1
    C1 --> C2
    C2 --> C3
    C3 --> CN
    CN -->|"idx = (idx+1) % N"| C1

    style STD fill:#4CAF50,color:#fff
    style Thread fill:#E8F5E9,color:#000
```

## 1.2 Execution Timeline

```mermaid
gantt
    title SingleThreadDeployer - Sequential Execution
    dateFormat X
    axisFormat %s

    section Thread 1
    Component A run()    :a1, 0, 2
    Component B run()    :b1, 2, 4
    Component C run()    :c1, 4, 6
    Component A run()    :a2, 6, 8
    Component B run()    :b2, 8, 10
    Component C run()    :c2, 10, 12
```

## 1.3 Sequence Diagram

```mermaid
sequenceDiagram
    participant D as Deployer
    participant A as Component A
    participant B as Component B
    participant C as Component C

    Note over D,C: Single Thread - Round Robin

    loop Forever (idx = 0, 1, 2, 0, 1, 2, ...)
        D->>A: components[0].run()
        A-->>D: Ok(())

        D->>B: components[1].run()
        B-->>D: Ok(())

        D->>C: components[2].run()
        C-->>D: Ok(())

        Note over D: idx = (idx + 1) % 3
    end
```

## 1.4 Flowchart

```mermaid
flowchart TD
    START["deploy()"]
    INIT["idx = 0<br/>length = components.len()"]
    RUN["components[idx].run()"]
    NEXT["idx = (idx + 1) % length"]

    START --> INIT
    INIT --> RUN
    RUN --> NEXT
    NEXT --> RUN

    style RUN fill:#4CAF50,color:#fff
```

---

# 2. AsyncSingleThreadDeployer

## 2.1 Architecture

```mermaid
flowchart TB
    subgraph ASTD["AsyncSingleThreadDeployer"]
        SYNC["components_sync:<br/>Vec&lt;Box&lt;dyn ActiveComponent&gt;&gt;"]
        ASYNC["components_async:<br/>Vec&lt;Arc&lt;dyn AsyncActiveComponent&gt;&gt;"]
        CB["callback: Option&lt;Box&lt;dyn Fn()&gt;&gt;"]
    end

    subgraph MainThread["Main Thread"]
        MAIN_LOOP["Round-robin loop"]
        S1["Sync 1"]
        S2["Sync 2"]
        A1_RUN["Async 1<br/>async_run()"]
    end

    subgraph BackgroundThreads["Background Threads"]
        T1["Thread: Async 1<br/>async_task()"]
        T2["Thread: Async 2<br/>async_task()"]
    end

    ASTD --> MainThread
    ASTD -->|"spawn at start"| BackgroundThreads

    style ASTD fill:#8BC34A,color:#fff
    style MainThread fill:#E8F5E9,color:#000
    style BackgroundThreads fill:#FFF3E0,color:#000
```

## 2.2 Execution Timeline

```mermaid
gantt
    title AsyncSingleThreadDeployer - Hybrid Execution
    dateFormat X
    axisFormat %s

    section Main Thread
    callback()           :cb1, 0, 1
    Sync A run()         :a1, 1, 3
    Sync B run()         :b1, 5, 7
    Async C async_run()  :c1, 9, 11
    callback()           :cb2, 13, 14

    section Background Thread 1
    Async C async_task() :active, ct1, 0, 15
    (long-running)       :ct2, 15, 30

    section Background Thread 2
    Async D async_task() :active, dt1, 0, 15
    (long-running)       :dt2, 15, 30
```

## 2.3 Sequence Diagram

```mermaid
sequenceDiagram
    participant D as Deployer
    participant S1 as Sync Component 1
    participant S2 as Sync Component 2
    participant A1 as Async Component 1
    participant T1 as Background Thread 1

    Note over D,T1: Initialization
    D->>T1: spawn async_task() thread
    activate T1

    Note over D,A1: Main Loop (Single Thread)
    loop Forever
        D->>D: callback() (if idx % N == 0)

        D->>S1: components_sync[0].run()
        S1-->>D: Ok(())

        D->>S2: components_sync[1].run()
        S2-->>D: Ok(())

        D->>A1: components_async[0].async_run()
        A1-->>D: Ok(())

        D->>D: sleep(2 seconds)
    end

    Note over T1: Runs independently
    loop Forever (in background)
        T1->>T1: async_run()
        T1->>T1: sleep(2 seconds)
    end
```

---

# 3. MultiThreadDeployer

## 3.1 Architecture

```mermaid
flowchart TB
    subgraph MTD["MultiThreadDeployer"]
        SYNC["components_sync:<br/>Vec&lt;Box&lt;dyn ActiveComponent&gt;&gt;"]
        ASYNC["components_async:<br/>Vec&lt;Arc&lt;dyn AsyncActiveComponent&gt;&gt;"]
        CB["callback: Option&lt;Box&lt;dyn Fn()&gt;&gt;"]
    end

    subgraph Threads["Spawned Threads"]
        T1["Thread 1<br/>Sync Component A"]
        T2["Thread 2<br/>Sync Component B"]
        T3["Thread 3<br/>Sync Component C"]
        T4["Thread 4<br/>Async Component D"]
        T5["Thread 5<br/>Callback Loop"]
    end

    MTD -->|"drain + spawn"| T1
    MTD -->|"drain + spawn"| T2
    MTD -->|"drain + spawn"| T3
    MTD -->|"Arc::clone + spawn"| T4
    MTD -->|"spawn"| T5

    style MTD fill:#2196F3,color:#fff
    style Threads fill:#E3F2FD,color:#000
```

## 3.2 Execution Timeline (Parallel)

```mermaid
gantt
    title MultiThreadDeployer - Parallel Execution
    dateFormat X
    axisFormat %s

    section Thread 1 (Sync A)
    run() :a1, 0, 2
    sleep :s1, 2, 4
    run() :a2, 4, 6
    sleep :s2, 6, 8

    section Thread 2 (Sync B)
    run() :b1, 0, 2
    sleep :sb1, 2, 4
    run() :b2, 4, 6
    sleep :sb2, 6, 8

    section Thread 3 (Sync C)
    run() :c1, 0, 2
    sleep :sc1, 2, 4
    run() :c2, 4, 6
    sleep :sc2, 6, 8

    section Thread 4 (Async D)
    async_run() :d1, 0, 2
    sleep :sd1, 2, 4
    async_run() :d2, 4, 6
    sleep :sd2, 6, 8

    section Thread 5 (Callback)
    callback() :cb1, 0, 1
    sleep :scb1, 1, 3
    callback() :cb2, 3, 4
    sleep :scb2, 4, 6
```

## 3.3 Sequence Diagram

```mermaid
sequenceDiagram
    participant D as Deployer
    participant T1 as Thread 1
    participant T2 as Thread 2
    participant T3 as Thread 3
    participant T4 as Thread 4

    Note over D,T4: deploy() - Spawn All Threads

    D->>T1: spawn(Sync A)
    D->>T2: spawn(Sync B)
    D->>T3: spawn(Sync C)
    D->>T4: spawn(Async D)

    par Thread 1
        loop Forever
            T1->>T1: component.run()
            T1->>T1: sleep(2s)
        end
    and Thread 2
        loop Forever
            T2->>T2: component.run()
            T2->>T2: sleep(2s)
        end
    and Thread 3
        loop Forever
            T3->>T3: component.run()
            T3->>T3: sleep(2s)
        end
    and Thread 4
        loop Forever
            T4->>T4: component.async_run()
            T4->>T4: sleep(2s)
        end
    end

    Note over D: Main thread runs callback loop
    loop Forever
        D->>D: callback()
        D->>D: sleep(2s)
    end
```

## 3.4 Thread Spawning Flowchart

```mermaid
flowchart TD
    START["deploy()"]
    HANDLES["handles = vec![]"]

    subgraph SpawnSync["Spawn Sync Threads"]
        DRAIN_SYNC["for component in<br/>components_sync.drain(..)"]
        SPAWN_SYNC["thread::spawn(move || loop {<br/>  component.run();<br/>  sleep(2s);<br/>})"]
        PUSH_SYNC["handles.push(handle)"]
    end

    subgraph SpawnAsync["Spawn Async Threads"]
        ITER_ASYNC["for component in<br/>components_async.iter()"]
        CLONE["comp = Arc::clone(component)"]
        SPAWN_ASYNC["thread::spawn(move || loop {<br/>  comp.async_run();<br/>  sleep(2s);<br/>})"]
        PUSH_ASYNC["handles.push(handle)"]
    end

    subgraph Callback["Callback Loop"]
        CB_CHECK{{"callback exists?"}}
        CB_LOOP["loop { callback(); sleep(2s); }"]
    end

    JOIN["for handle in handles {<br/>  handle.join();<br/>}"]

    START --> HANDLES
    HANDLES --> DRAIN_SYNC
    DRAIN_SYNC --> SPAWN_SYNC
    SPAWN_SYNC --> PUSH_SYNC
    PUSH_SYNC -->|"next component"| DRAIN_SYNC
    DRAIN_SYNC -->|"done"| ITER_ASYNC
    ITER_ASYNC --> CLONE
    CLONE --> SPAWN_ASYNC
    SPAWN_ASYNC --> PUSH_ASYNC
    PUSH_ASYNC -->|"next component"| ITER_ASYNC
    ITER_ASYNC -->|"done"| CB_CHECK
    CB_CHECK -->|"Yes"| CB_LOOP
    CB_CHECK -->|"No"| JOIN
    CB_LOOP -->|"never returns"| JOIN

    style SpawnSync fill:#4CAF50,color:#fff
    style SpawnAsync fill:#FF9800,color:#fff
    style Callback fill:#2196F3,color:#fff
```

---

# 4. PreciseMultithreadDeployer

## 4.1 Architecture

```mermaid
flowchart TB
    subgraph PMTD["PreciseMultithreadDeployer"]
        COMP["components:<br/>Vec&lt;Arc&lt;Mutex&lt;dyn PeriodBasedActiveComponent&gt;&gt;&gt;"]
        CB["callback: Option&lt;Box&lt;dyn Fn() + Send&gt;&gt;"]
    end

    subgraph Threads["Component Threads"]
        T1["Thread 1<br/>Component A<br/>Period: 10ms"]
        T2["Thread 2<br/>Component B<br/>Period: 20ms"]
        T3["Thread 3<br/>Component C<br/>Period: 50ms"]
    end

    subgraph Timing["Precision Timing"]
        SLEEP["thread::sleep()<br/>(bulk delay)"]
        SPIN["spin_loop()<br/>(final precision)"]
    end

    PMTD --> Threads
    Threads --> Timing

    style PMTD fill:#FF9800,color:#fff
    style Timing fill:#FFF3E0,color:#000
```

## 4.2 Hybrid Precision Sleep

```mermaid
flowchart TD
    START["hybrid_precision_sleep(target_time)"]
    NOW["now = Instant::now()"]
    CHECK_PAST{{"target_time <= now?"}}
    RETURN_EARLY["return (already past)"]

    CALC["remaining = target - now"]
    CHECK_BULK{{"remaining > 1ms?"}}
    BULK_SLEEP["thread::sleep(remaining - 1ms)"]

    SPIN_LOOP["while Instant::now() < target {<br/>  hint::spin_loop();<br/>}"]
    DONE["return (precise timing achieved)"]

    START --> NOW
    NOW --> CHECK_PAST
    CHECK_PAST -->|"Yes"| RETURN_EARLY
    CHECK_PAST -->|"No"| CALC
    CALC --> CHECK_BULK
    CHECK_BULK -->|"Yes"| BULK_SLEEP
    CHECK_BULK -->|"No"| SPIN_LOOP
    BULK_SLEEP --> SPIN_LOOP
    SPIN_LOOP --> DONE

    style BULK_SLEEP fill:#4CAF50,color:#fff
    style SPIN_LOOP fill:#FF5722,color:#fff
```

## 4.3 Execution Timeline (Different Periods)

```mermaid
gantt
    title PreciseMultithreadDeployer - Period-Based Execution
    dateFormat X
    axisFormat %s

    section Thread 1 (10ms period)
    run() :a1, 0, 1
    run() :a2, 10, 11
    run() :a3, 20, 21
    run() :a4, 30, 31
    run() :a5, 40, 41
    run() :a6, 50, 51

    section Thread 2 (20ms period)
    run() :b1, 0, 2
    run() :b2, 20, 22
    run() :b3, 40, 42

    section Thread 3 (50ms period)
    run() :c1, 0, 3
    run() :c2, 50, 53
```

## 4.4 Per-Thread Execution Loop

```mermaid
sequenceDiagram
    participant T as Thread
    participant C as Component<br/>(Arc&lt;Mutex&gt;)
    participant S as Subthread

    Note over T,S: Initialization
    T->>C: lock().period()
    C-->>T: Duration (e.g., 10ms)
    T->>T: next_run = Instant::now()

    loop Forever
        T->>T: hybrid_precision_sleep(next_run)

        Note over T,S: Spawn subthread for execution
        T->>S: spawn(component.run())
        activate S
        S->>C: lock()
        C-->>S: MutexGuard
        S->>C: run()
        C-->>S: Ok(())
        S->>S: drop(guard)
        deactivate S

        Note over T: Subthread detached (drop handle)
        T->>T: next_run += period

        Note right of T: Drift-free scheduling!
    end
```

## 4.5 Subthread Spawning Pattern

```mermaid
flowchart TB
    subgraph MainLoop["Main Component Thread"]
        WAIT["Wait until next_run"]
        CLONE["component_clone = Arc::clone(&component)"]
        SPAWN["subthread = thread::spawn(...)"]
        DROP["drop(subthread_handle)"]
        SCHEDULE["next_run += period"]
    end

    subgraph Subthread["Spawned Subthread"]
        LOCK["comp = component_clone.lock()"]
        RUN["comp.run()"]
        UNLOCK["drop(guard)"]
    end

    WAIT --> CLONE
    CLONE --> SPAWN
    SPAWN -.->|"spawns"| LOCK
    LOCK --> RUN
    RUN --> UNLOCK
    SPAWN --> DROP
    DROP --> SCHEDULE
    SCHEDULE --> WAIT

    style MainLoop fill:#FF9800,color:#fff
    style Subthread fill:#E3F2FD,color:#000
```

---

# 5. Deployer Comparison

## 5.1 Feature Comparison

```mermaid
flowchart LR
    subgraph Features["Feature Comparison"]
        subgraph ST["SingleThread"]
            ST1["✓ Simple"]
            ST2["✓ No sync needed"]
            ST3["✗ Sequential only"]
            ST4["✗ No timing control"]
        end

        subgraph MT["MultiThread"]
            MT1["✓ Parallel execution"]
            MT2["✓ Sync + Async"]
            MT3["✗ Fixed 2s period"]
            MT4["✗ Sleep imprecision"]
        end

        subgraph PMT["PreciseMultithread"]
            PMT1["✓ Per-component period"]
            PMT2["✓ Drift-free timing"]
            PMT3["✓ Hybrid precision"]
            PMT4["✓ Subthread execution"]
        end
    end

    ST --> MT
    MT --> PMT

    style ST fill:#4CAF50,color:#fff
    style MT fill:#2196F3,color:#fff
    style PMT fill:#FF9800,color:#fff
```

## 5.2 Decision Flowchart

```mermaid
flowchart TD
    START["Choose Deployer"]

    Q1{{"Need parallel<br/>execution?"}}
    Q2{{"Have async<br/>components?"}}
    Q3{{"Need precise<br/>timing?"}}
    Q4{{"Need RMS<br/>scheduling?"}}

    ST["SingleThread<br/>Deployer"]
    AST["AsyncSingleThread<br/>Deployer"]
    MT["MultiThread<br/>Deployer"]
    PMT["PreciseMultithread<br/>Deployer"]
    SPMT["ScheduledPrecise<br/>Deployer"]

    START --> Q1
    Q1 -->|"No"| Q2
    Q2 -->|"No"| ST
    Q2 -->|"Yes"| AST

    Q1 -->|"Yes"| Q3
    Q3 -->|"No"| MT
    Q3 -->|"Yes"| Q4
    Q4 -->|"No"| PMT
    Q4 -->|"Yes"| SPMT

    style ST fill:#4CAF50,color:#fff
    style AST fill:#8BC34A,color:#fff
    style MT fill:#2196F3,color:#fff
    style PMT fill:#FF9800,color:#fff
    style SPMT fill:#9C27B0,color:#fff
```

## 5.3 Thread Model Comparison

```mermaid
flowchart TB
    subgraph Single["SingleThreadDeployer"]
        S_T1["Thread 1"]
        S_C1["A"] --> S_C2["B"] --> S_C3["C"]
        S_C3 --> S_C1
    end

    subgraph Multi["MultiThreadDeployer"]
        M_T1["Thread 1<br/>Component A"]
        M_T2["Thread 2<br/>Component B"]
        M_T3["Thread 3<br/>Component C"]
    end

    subgraph Precise["PreciseMultithreadDeployer"]
        P_T1["Thread 1<br/>A (10ms)"]
        P_T2["Thread 2<br/>B (20ms)"]
        P_T3["Thread 3<br/>C (50ms)"]
        P_SUB["Subthreads<br/>for run()"]
    end

    style Single fill:#4CAF50,color:#fff
    style Multi fill:#2196F3,color:#fff
    style Precise fill:#FF9800,color:#fff
```

---

# 6. Timing Precision Comparison

## 6.1 Sleep vs Hybrid Precision

```mermaid
flowchart LR
    subgraph ThreadSleep["thread::sleep() Only"]
        TS1["Target: 10ms"]
        TS2["Actual: 10-25ms"]
        TS3["❌ Drift accumulates"]
    end

    subgraph Hybrid["Hybrid Precision"]
        H1["Target: 10ms"]
        H2["sleep(9ms) + spin(1ms)"]
        H3["Actual: ~10ms"]
        H4["✓ Drift-free"]
    end

    ThreadSleep -->|"vs"| Hybrid

    style ThreadSleep fill:#FFCDD2,color:#000
    style Hybrid fill:#C8E6C9,color:#000
```

## 6.2 Drift-Free Scheduling

```mermaid
sequenceDiagram
    participant T as Thread
    participant NOW as Instant::now()

    Note over T,NOW: Drift-Free Scheduling

    T->>T: next_run = now()
    T->>T: period = 10ms

    loop Iteration 1
        T->>T: sleep until next_run
        T->>T: run() takes 3ms
        T->>T: next_run += 10ms
        Note right of T: next_run = 10ms<br/>(not now + 10ms!)
    end

    loop Iteration 2
        T->>T: sleep until next_run (10ms)
        T->>T: run() takes 5ms
        T->>T: next_run += 10ms
        Note right of T: next_run = 20ms
    end

    loop Iteration 3
        T->>T: sleep until next_run (20ms)
        T->>T: run() takes 2ms
        T->>T: next_run += 10ms
        Note right of T: next_run = 30ms<br/>Still perfectly aligned!
    end
```

---

# 7. Flight System Deployment Example

## 7.1 MultiThreadDeployer Configuration

```mermaid
flowchart TB
    subgraph Setup["Setup in main()"]
        CREATE["deployer = MultiThreadDeployer::new()"]
        ADD1["add_sync_component(sensor)"]
        ADD2["add_sync_component(actuator)"]
        ADD3["add_sync_component(fc)"]
        ADD4["add_async_component(manual)"]
        ADD5["add_callback(increment_time)"]
        DEPLOY["deployer.deploy()"]
    end

    subgraph Runtime["Runtime Threads"]
        T1["Thread 1<br/>AirDataSensor<br/>run() loop"]
        T2["Thread 2<br/>ElevatorActuator<br/>run() loop"]
        T3["Thread 3<br/>FlightController<br/>run() loop"]
        T4["Thread 4<br/>ManualControls<br/>async_run() loop"]
        T5["Main Thread<br/>increment_time()<br/>callback loop"]
    end

    Setup --> Runtime

    style T1 fill:#4CAF50,color:#fff
    style T2 fill:#9C27B0,color:#fff
    style T3 fill:#2196F3,color:#fff
    style T4 fill:#FF9800,color:#fff
    style T5 fill:#607D8B,color:#fff
```

## 7.2 Component Interaction During Deployment

```mermaid
sequenceDiagram
    participant T1 as Thread 1<br/>AirDataSensor
    participant T2 as Thread 2<br/>FlightController
    participant T3 as Thread 3<br/>ElevatorActuator
    participant T4 as Thread 4<br/>ManualControls
    participant DP as DataPorts
    participant RPC as RPC Channels

    par All Threads Running
        loop Thread 1
            T1->>T1: update sensors
            T1->>DP: write altitude, airspeed
            T1->>T1: sleep(2s)
        end
    and
        loop Thread 2
            T2->>DP: read altitude, airspeed
            T2->>T2: calculate adjustment
            T2->>RPC: dispatch(raise)
            RPC-->>T3: handle request
            T3-->>RPC: return result
            RPC-->>T2: receive result
            T2->>DP: write display message
            T2->>T2: sleep(2s)
        end
    and
        loop Thread 3
            T3->>RPC: listen for requests
            T3->>T3: handle(raise/lower)
            T3->>T3: sleep(2s)
        end
    and
        loop Thread 4
            T4->>DP: read display message
            T4->>T4: write to panel.txt
            T4->>T4: sleep(2s)
        end
    end
```

---

## Summary Table

| Deployer | Threading | Timing | Use Case |
|----------|-----------|--------|----------|
| **SingleThread** | 1 thread | None | Testing, simple systems |
| **AsyncSingleThread** | 1 main + N background | Fixed 2s | Async tasks + sync loop |
| **MultiThread** | N threads | Fixed 2s | Parallel execution |
| **PreciseMultithread** | N threads | Per-component period | Real-time systems |
| **ScheduledPrecise** | N threads + RMS | Period + Priority | Hard real-time |

---

## Usage Notes

### Viewing Mermaid Diagrams
1. **GitHub/GitLab**: Renders automatically
2. **VS Code**: "Markdown Preview Mermaid Support" extension
3. **Online**: [Mermaid Live Editor](https://mermaid.live/)

### Recommended Diagrams for Presentation
- **Slide: Overview** → "Overview: Five Deployment Strategies"
- **Slide: SingleThread** → "1.2 Execution Timeline"
- **Slide: MultiThread** → "3.2 Execution Timeline (Parallel)"
- **Slide: Precise** → "4.3 Execution Timeline (Different Periods)"
- **Slide: Comparison** → "5.2 Decision Flowchart"
- **Slide: Timing** → "6.2 Drift-Free Scheduling"
