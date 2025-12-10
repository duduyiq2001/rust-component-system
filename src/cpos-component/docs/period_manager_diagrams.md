# Period Manager Interaction Diagrams

This document contains Mermaid diagrams illustrating how the Period Manager handles component rate change requests, performs period recalculation and schedulability analysis, and broadcasts period changes.

---

## 1. High-Level Period Management Overview

```mermaid
flowchart TB
    subgraph Components["Active Components"]
        C1[Component A<br/>period: 10ms]
        C2[Component B<br/>period: 20ms]
        C3[Component C<br/>period: 40ms]
    end

    subgraph PeriodManager["Period Manager"]
        RQ[Request Queue<br/>MultiSlotPort]
        PM[Period Manager<br/>Run Loop]
        HS[Harmonic Strategy<br/>StrictHarmonic or Proportional]
        SS[Schedulability Strategy<br/>RMS Analysis]
    end

    C1 -->|"request_period_change(5ms)"| RQ
    RQ -->|"read_queue()"| PM
    PM -->|"calculate_harmonic_periods()"| HS
    HS -->|"new period set"| PM
    PM -->|"test_schedulability()"| SS
    SS -->|"schedulable?"| PM
    PM -->|"modify_period()"| C1
    PM -->|"modify_period()"| C2
    PM -->|"modify_period()"| C3

    style RQ stroke:#1976d2,stroke-width:2px
    style PM stroke:#f57c00,stroke-width:2px
    style HS stroke:#388e3c,stroke-width:2px
    style SS stroke:#c2185b,stroke-width:2px
```

---

## 2. Detailed Sequence Diagram: Period Change Request Flow

```mermaid
sequenceDiagram
    autonumber
    participant Comp as Component
    participant Writer as MultiSlotPortWriter
    participant Queue as Request Queue
    participant PM as PeriodManager
    participant HS as HarmonicStrategy
    participant SS as SchedulabilityStrategy
    participant AllComps as All Components

    Note over Comp: Component detects need<br/>for period change

    Comp->>Comp: request_period_change(new_period)
    Comp->>Writer: write_value(PeriodChangeRequest)
    Writer->>Queue: Push to lock-free queue

    Note over PM: Run loop polling

    loop Every 10ms
        PM->>Queue: read_queue()
    end

    Queue-->>PM: PeriodChangeRequest {<br/>component_name,<br/>new_period}

    Note over PM: === Validation Phase ===

    PM->>PM: Validate period > 0
    alt Invalid period
        PM-->>Comp: Error: InvalidPeriod
    end

    PM->>PM: Check component exists
    alt Component not found
        PM-->>Comp: Error: ComponentNotFound
    end

    Note over PM: === Harmonic Calculation Phase ===

    PM->>PM: get_all_component_periods()
    PM->>HS: calculate_harmonic_periods(<br/>current_periods,<br/>requesting_component,<br/>requested_period,<br/>period_options)

    Note over HS: Sort by min period,<br/>build harmonic zones,<br/>traverse & select optimal

    alt No valid harmonic config
        HS-->>PM: None
        PM-->>Comp: Error: InvalidPeriod
    else Valid config found
        HS-->>PM: Vec<(component_name, new_period)>
    end

    Note over PM: === Schedulability Analysis Phase ===

    PM->>SS: test_schedulability(<br/>periods_with_exec,<br/>harmonic=true)

    Note over SS: Calculate utilization:<br/>U = Σ(exec_time / period)<br/>Check bound: U ≤ 1.0 (harmonic)

    alt Not schedulable
        SS-->>PM: false
        PM-->>Comp: Error: NotSchedulable
    else Schedulable
        SS-->>PM: true
    end

    Note over PM: === Broadcast Phase ===

    PM->>AllComps: notify_components(changes)

    loop For each component
        PM->>AllComps: modify_period(new_period)
        AllComps->>AllComps: Update internal period
    end

    PM-->>Comp: Ok(())
```

---

## 3. Component Request Flow (Detailed View)

```mermaid
flowchart LR
    subgraph Component["Active Component"]
        RT["Runtime Logic<br/>run()"]
        RPC["request_period_change()<br/>new_period: Duration"]
        WR["get_request_writer()<br/>→ MultiSlotPortWriter"]
    end

    subgraph Request["PeriodChangeRequest"]
        REQ["{ component_name: String,<br/>  new_period: Duration }"]
    end

    subgraph Queue["MultiSlotPort Queue"]
        ARR["Lock-Free ArrayQueue<br/>crossbeam"]
    end

    RT -->|"detects mode change"| RPC
    RPC --> WR
    WR -->|"write_value()"| REQ
    REQ -->|"push"| ARR

    style RT stroke:#1976d2,stroke-width:2px
    style RPC stroke:#f57c00,stroke-width:2px
    style ARR stroke:#388e3c,stroke-width:2px
```

---

## 4. Period Manager State Machine

```mermaid
stateDiagram-v2
    [*] --> Idle: Start

    Idle --> CheckQueue: Timer (10ms)
    CheckQueue --> Idle: No request
    CheckQueue --> ValidateRequest: Request found

    ValidateRequest --> RejectInvalid: period == 0
    ValidateRequest --> CheckComponent: period > 0

    RejectInvalid --> Idle: InvalidPeriod error

    CheckComponent --> RejectNotFound: Component missing
    CheckComponent --> CalculateHarmonic: Component exists

    RejectNotFound --> Idle: ComponentNotFound error

    CalculateHarmonic --> RejectNoSolution: No harmonic config
    CalculateHarmonic --> TestSchedulability: Valid periods found

    RejectNoSolution --> Idle: InvalidPeriod error

    TestSchedulability --> RejectNotSchedulable: U > bound
    TestSchedulability --> BroadcastChanges: U ≤ bound

    RejectNotSchedulable --> Idle: NotSchedulable error

    BroadcastChanges --> NotifyComponents: Call modify_period()
    NotifyComponents --> Idle: Success

    note right of CalculateHarmonic
        Uses HarmonicPeriodStrategy:
        - ProportionalHarmonicStrategy
        - StrictHarmonicStrategy
    end note

    note right of TestSchedulability
        Uses SchedulabilityStrategy:
        - RMSSchedulabilityStrategy
        - StrictSchedulabilityStrategy
    end note
```

---

## 5. Harmonic Period Strategy Decision Flow

```mermaid
flowchart TB
    subgraph Input["Input"]
        CP["Current Periods<br/>HashMap&lt;String, (Duration, Duration)&gt;"]
        RC["Requesting Component"]
        RP["Requested Period"]
        PO["Period Options<br/>HashMap&lt;String, Vec&lt;Duration&gt;&gt;"]
    end

    subgraph StrictHarmonicStrategy["Strict Harmonic Strategy Algorithm"]
        V1["Validate: requested_period ∈ options?"]
        S1["Sort components by min period"]
        S2["Build harmonic zones<br/>for each adjacent pair"]
        S3["Calculate multiplier range:<br/>m_min, m_max"]
        S4["Compute intersection:<br/>merge_join(scaled, next_options)"]
        S5["Traverse zones backward<br/>to find all valid paths"]
        S6["Calculate utilization<br/>for each configuration"]
        S7["Select config with<br/>highest utilization ≤ 1.0"]
    end

    subgraph Output["Output"]
        OUT["Vec&lt;(String, Duration)&gt;<br/>New period assignments"]
        NONE["None<br/>No valid configuration"]
    end

    CP --> V1
    RC --> V1
    RP --> V1
    PO --> V1

    V1 -->|"No"| NONE
    V1 -->|"Yes"| S1
    S1 --> S2
    S2 --> S3
    S3 --> S4
    S4 --> S5
    S5 -->|"No paths"| NONE
    S5 -->|"Paths found"| S6
    S6 --> S7
    S7 --> OUT

    style V1 stroke:#d32f2f,stroke-width:2px
    style S4 stroke:#388e3c,stroke-width:2px
    style S7 stroke:#1976d2,stroke-width:2px
```

---

## 6. Schedulability Analysis Flow

```mermaid
flowchart TB
    subgraph Input["Input"]
        PER["Periods with Exec Times<br/>HashMap&lt;String, (period, exec_time)&gt;"]
        HARM["Harmonic Flag<br/>bool"]
    end

    subgraph RMSAnalysis["RMS Schedulability Analysis"]
        U1["For each component:<br/>U_i = exec_time_i / period_i"]
        U2["Total Utilization:<br/>U = Σ U_i"]
        B1{"Harmonic?"}
        B2["Bound = 1.0<br/>(100% utilization OK)"]
        B3["Bound = n(2^(1/n) - 1)<br/>(Liu & Layland)"]
        C1{"U ≤ Bound?"}
    end

    subgraph Output["Output"]
        PASS["Schedulable"]
        FAIL["Not Schedulable"]
    end

    PER --> U1
    HARM --> B1
    U1 --> U2
    U2 --> C1

    B1 -->|"true"| B2
    B1 -->|"false"| B3
    B2 --> C1
    B3 --> C1

    C1 -->|"Yes"| PASS
    C1 -->|"No"| FAIL

    style B2 stroke:#388e3c,stroke-width:2px
    style B3 stroke:#f57c00,stroke-width:2px
    style PASS stroke:#388e3c,stroke-width:2px
    style FAIL stroke:#d32f2f,stroke-width:2px
```

---

## 7. Period Broadcast (Notify Components) Flow

```mermaid
flowchart TB
    subgraph Manager["Period Manager"]
        NC["notify_components(<br/>changes: &[(String, Duration)])"]
    end

    subgraph Registry["Component Registry"]
        SC["single_period_components<br/>RwLock&lt;HashMap&gt;"]
        DC["dual_period_components<br/>RwLock&lt;HashMap&gt;"]
    end

    subgraph Components["Registered Components"]
        C1["Component A<br/>PeriodBasedActiveComponent"]
        C2["Component B<br/>PeriodBasedActiveComponent"]
        C3["Component C<br/>DualPeriodAsyncComponent"]
    end

    NC -->|"read lock"| SC
    NC -->|"read lock"| DC

    SC -->|"get(component_id)"| C1
    SC -->|"get(component_id)"| C2
    DC -->|"get(component_id)"| C3

    NC -->|"modify_period(10ms)"| C1
    NC -->|"modify_period(20ms)"| C2
    NC -->|"modify_period1(15ms)"| C3
    NC -->|"modify_period2(30ms)"| C3

    style NC stroke:#f57c00,stroke-width:2px
    style SC stroke:#1976d2,stroke-width:2px
    style DC stroke:#1976d2,stroke-width:2px
```

---

## 8. Dual-Period Component Interaction

```mermaid
sequenceDiagram
    participant Part1 as Component Part1<br/>(Fast: 10ms)
    participant Part2 as Component Part2<br/>(Slow: 50ms)
    participant PM as Period Manager
    participant HS as Harmonic Strategy

    Note over Part1,Part2: Dual-period component has<br/>two independent execution threads

    Part1->>PM: request_period_change1(5ms)

    Note over PM: Request uses name:<br/>"ComponentName_part1"

    PM->>HS: calculate_harmonic_periods()

    Note over HS: Both part1 and part2 periods<br/>included in harmonic calculation

    HS-->>PM: [(part1, 5ms), (part2, 25ms), ...]

    PM->>PM: test_schedulability()
    PM->>Part1: modify_period1(5ms)
    PM->>Part2: modify_period2(25ms)

    Note over Part1,Part2: Both parts updated<br/>to maintain harmonic relationship
```

---

## 9. Complete System Architecture

```mermaid
flowchart TB
    subgraph Deployer["Precise Multithread Deployer"]
        DEP["Creates & manages all threads"]
    end

    subgraph Components["Component Layer"]
        subgraph Single["Single-Period Components"]
            S1["Sensor<br/>period: 10ms"]
            S2["Controller<br/>period: 20ms"]
        end
        subgraph Dual["Dual-Period Components"]
            D1["Actuator Part1<br/>period1: 5ms"]
            D2["Actuator Part2<br/>period2: 40ms"]
        end
    end

    subgraph Management["Period Management Layer"]
        PM["Period Manager Thread"]
        subgraph Strategies["Pluggable Strategies"]
            HS1["ProportionalHarmonicStrategy"]
            HS2["StrictHarmonicStrategy"]
            SS1["RMSSchedulabilityStrategy"]
            SS2["StrictSchedulabilityStrategy"]
        end
        RQ["Request Queue<br/>MultiSlotPort"]
    end

    subgraph Communication["Request Flow"]
        REQ["PeriodChangeRequest"]
    end

    DEP -->|"spawn"| S1
    DEP -->|"spawn"| S2
    DEP -->|"spawn"| D1
    DEP -->|"spawn"| D2
    DEP -->|"spawn"| PM

    DEP -->|"register"| PM

    S1 -.->|"request"| REQ
    S2 -.->|"request"| REQ
    D1 -.->|"request"| REQ
    D2 -.->|"request"| REQ

    REQ --> RQ
    RQ --> PM

    PM --> HS1
    PM --> HS2
    PM --> SS1
    PM --> SS2

    PM -->|"notify"| S1
    PM -->|"notify"| S2
    PM -->|"notify"| D1
    PM -->|"notify"| D2

    style PM stroke:#f57c00,stroke-width:2px
    style RQ stroke:#1976d2,stroke-width:2px
    style HS2 stroke:#388e3c,stroke-width:2px
    style SS1 stroke:#c2185b,stroke-width:2px
```

---

## 10. Timeline View: Period Change Processing

```mermaid
gantt
    title Period Change Request Timeline
    dateFormat X
    axisFormat %L ms

    section Component
    Detect mode change       :a1, 0, 5
    request_period_change()  :a2, 5, 2
    (waiting for response)   :a3, 7, 43

    section Queue
    Push request to queue    :b1, 7, 1
    Request in queue         :b2, 8, 2

    section Period Manager
    Poll queue (idle)        :c0, 0, 10
    Read request             :c1, 10, 2
    Validate request         :c2, 12, 3
    Get all periods          :c3, 15, 5
    Calculate harmonic       :c4, 20, 10
    Test schedulability      :c5, 30, 5
    Broadcast to components  :c6, 35, 10

    section All Components
    Receive modify_period()  :d1, 35, 5
    Update internal state    :d2, 40, 5
    Continue with new period :d3, 45, 10
```

---

## 11. Error Handling Scenarios

```mermaid
flowchart TB
    REQ["Period Change Request"]

    REQ --> V1{"Period > 0?"}
    V1 -->|"No"| E1["InvalidPeriod<br/>Zero or negative period"]

    V1 -->|"Yes"| V2{"Component<br/>registered?"}
    V2 -->|"No"| E2["ComponentNotFound<br/>Unknown component name"]

    V2 -->|"Yes"| V3{"Period in<br/>allowed options?<br/>(Strict only)"}
    V3 -->|"No"| E3["InvalidPeriod<br/>Not in discrete options"]

    V3 -->|"Yes"| V4{"Harmonic config<br/>exists?"}
    V4 -->|"No"| E4["InvalidPeriod<br/>No harmonic solution"]

    V4 -->|"Yes"| V5{"Schedulable?<br/>U ≤ bound"}
    V5 -->|"No"| E5["NotSchedulable<br/>Utilization too high"]

    V5 -->|"Yes"| OK["Success<br/>Period changed"]

    style E1 stroke:#d32f2f,stroke-width:2px
    style E2 stroke:#d32f2f,stroke-width:2px
    style E3 stroke:#d32f2f,stroke-width:2px
    style E4 stroke:#d32f2f,stroke-width:2px
    style E5 stroke:#d32f2f,stroke-width:2px
    style OK stroke:#388e3c,stroke-width:2px
```

---

## 12. Simple Slide Version: Period Management Flow

```mermaid
flowchart LR
    subgraph Step1["1. Request"]
        C["Component"]
        R["Rate Change<br/>Request"]
        C -->|"request_period_change()"| R
    end

    subgraph Step2["2. Calculate"]
        H["Harmonic<br/>Strategy"]
        R -->|"queue"| H
    end

    subgraph Step3["3. Verify"]
        S["Schedulability<br/>Analysis"]
        H -->|"new periods"| S
    end

    subgraph Step4["4. Broadcast"]
        B["Notify All<br/>Components"]
        S -->|"if schedulable"| B
    end

    subgraph Step5["5. Update"]
        ALL["All Components<br/>Updated"]
        B -->|"modify_period()"| ALL
    end

    style Step1 stroke:#1976d2,stroke-width:2px
    style Step2 stroke:#388e3c,stroke-width:2px
    style Step3 stroke:#f57c00,stroke-width:2px
    style Step4 stroke:#c2185b,stroke-width:2px
    style Step5 stroke:#7b1fa2,stroke-width:2px
```

---

## Summary

These diagrams illustrate the complete period management workflow in CPOS:

1. **Request Initiation**: Components detect mode changes and call `request_period_change()`
2. **Queue Communication**: Requests are sent via lock-free `MultiSlotPort` queue
3. **Validation**: Period manager validates the request (non-zero, component exists)
4. **Harmonic Calculation**: Strategy calculates new periods maintaining harmonic relationships
5. **Schedulability Test**: RMS analysis verifies the new period set is schedulable
6. **Broadcast**: All affected components receive their new periods via `modify_period()`

Key differentiator from CAmkES: This entire flow happens **at runtime**, enabling dynamic adaptation to changing system conditions.
