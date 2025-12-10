# CPOS Inter-Component Communication Diagrams

This document contains Mermaid diagrams for all communication mechanisms in the CPOS framework.

---

## Overview: Three Communication Mechanisms

```mermaid
flowchart TB
    subgraph CPOS["CPOS Communication Mechanisms"]
        subgraph DP["1. DataPort"]
            DP_DESC["Single-writer, Multi-reader<br/>Shared Memory<br/>RwLock + AtomicBool"]
        end

        subgraph MSP["2. MultiSlotPort"]
            MSP_DESC["Multi-writer, Single-reader<br/>Queued Communication<br/>Lock-free ArrayQueue"]
        end

        subgraph PC["3. ProcedureCall"]
            PC_DESC["RPC Abstraction<br/>Request/Response Pattern<br/>Built on DataPort"]
        end
    end

    style DP fill:#4CAF50,color:#fff
    style MSP fill:#2196F3,color:#fff
    style PC fill:#FF9800,color:#fff
```

---

# 1. DataPort (Shared Memory)

## 1.1 DataPort Architecture

```mermaid
flowchart LR
    subgraph DataPort["DataPort&lt;T&gt;"]
        subgraph Internal["Internal Structure"]
            DATA["Arc&lt;RwLock&lt;T&gt;&gt;<br/>Shared Data"]
            FLAG["Arc&lt;AtomicBool&gt;<br/>data_ready flag"]
        end
    end

    subgraph Writer["DataPortWriter&lt;T&gt;"]
        W["write_value()<br/>write_value_overwrite()"]
    end

    subgraph Readers["DataPortReader&lt;T&gt; (Multiple)"]
        R1["Reader 1"]
        R2["Reader 2"]
        R3["Reader N"]
    end

    DataPort -->|".writer()"| Writer
    DataPort -->|".reader()"| R1
    DataPort -->|".reader()"| R2
    DataPort -->|".reader()"| R3

    Writer -->|"Arc::clone"| DATA
    Writer -->|"Arc::clone"| FLAG
    R1 -->|"Arc::clone"| DATA
    R1 -->|"Arc::clone"| FLAG

    style DataPort fill:#4CAF50,color:#fff
    style Writer fill:#FF5722,color:#fff
    style Readers fill:#2196F3,color:#fff
```

## 1.2 DataPort Write Flow

```mermaid
sequenceDiagram
    participant W as DataPortWriter
    participant Flag as AtomicBool<br/>(data_ready)
    participant Lock as RwLock&lt;T&gt;
    participant Data as Shared Data

    Note over W,Data: write_value() - Blocking Write
    W->>Flag: load(Acquire)
    alt data_ready == false
        W->>Lock: write() - acquire write lock
        Lock-->>W: WriteGuard
        W->>Data: *guard = new_data
        W->>Flag: store(true, Release)
        Note right of W: Success!
    else data_ready == true
        Note right of W: Error: "data can not be written to!"
    end

    Note over W,Data: write_value_overwrite() - Always Write
    W->>Lock: write() - acquire write lock
    Lock-->>W: WriteGuard
    W->>Data: *guard = new_data
    W->>Flag: store(true, Release)
    Note right of W: Always succeeds
```

## 1.3 DataPort Read Flow

```mermaid
sequenceDiagram
    participant R as DataPortReader
    participant Flag as AtomicBool<br/>(data_ready)
    participant Lock as RwLock&lt;T&gt;
    participant Data as Shared Data

    Note over R,Data: read_value()
    R->>Flag: is_ready() - load(Acquire)
    alt data_ready == false
        R-->>R: return None
    else data_ready == true
        R->>Lock: read() - acquire read lock
        Lock-->>R: ReadGuard
        R->>Data: access via guard
        R-->>R: return Some(guard)
    end

    Note over R,Data: reset() - After processing
    R->>Flag: store(false, Release)
    Note right of R: Ready for next write
```

## 1.4 DataPort State Machine

```mermaid
stateDiagram-v2
    [*] --> Empty: new(initial)

    Empty --> DataReady: write_value(data)
    Empty --> DataReady: write_value_overwrite(data)

    DataReady --> DataReady: write_value() BLOCKED
    DataReady --> DataReady: write_value_overwrite(data)
    DataReady --> Reading: read_value()

    Reading --> Empty: reset()
    Reading --> Reading: read_value() (multiple readers)

    note right of Empty: data_ready = false
    note right of DataReady: data_ready = true
    note right of Reading: ReadGuard held
```

## 1.5 DataPort Multi-Reader Pattern

```mermaid
flowchart TB
    subgraph Producer["Producer Component"]
        W["DataPortWriter&lt;f32&gt;"]
    end

    subgraph SharedMemory["Shared Memory Region"]
        DP["DataPort&lt;f32&gt;<br/>altitude = 30000.0"]
    end

    subgraph Consumers["Consumer Components"]
        R1["Reader 1<br/>FlightController"]
        R2["Reader 2<br/>DisplaySystem"]
        R3["Reader 3<br/>Logger"]
    end

    W ==>|"write_value_overwrite()"| DP
    DP -->|"read_value()"| R1
    DP -->|"read_value()"| R2
    DP -->|"read_value()"| R3

    style Producer fill:#FF5722,color:#fff
    style SharedMemory fill:#4CAF50,color:#fff
    style Consumers fill:#2196F3,color:#fff
```

---

# 2. MultiSlotPort (Queued Communication)

## 2.1 MultiSlotPort Architecture

```mermaid
flowchart LR
    subgraph MultiSlotPort["MultiSlotPort&lt;T&gt;"]
        subgraph Internal["Internal Structure"]
            QUEUE["Arc&lt;ArrayQueue&lt;T&gt;&gt;<br/>Lock-free Bounded Queue<br/>crossbeam_queue"]
        end
    end

    subgraph Writers["MultiSlotPortWriter&lt;T&gt; (Multiple)"]
        W1["Writer 1"]
        W2["Writer 2"]
        W3["Writer N"]
    end

    subgraph Reader["MultiSlotPortReader&lt;T&gt;"]
        R["read_queue()"]
    end

    W1 -->|".writer()"| MultiSlotPort
    W2 -->|".writer()"| MultiSlotPort
    W3 -->|".writer()"| MultiSlotPort
    MultiSlotPort -->|".reader()"| Reader

    W1 -->|"Arc::clone"| QUEUE
    W2 -->|"Arc::clone"| QUEUE
    W3 -->|"Arc::clone"| QUEUE
    R -->|"Arc::clone"| QUEUE

    style MultiSlotPort fill:#2196F3,color:#fff
    style Writers fill:#FF5722,color:#fff
    style Reader fill:#4CAF50,color:#fff
```

## 2.2 MultiSlotPort Queue Operations

```mermaid
sequenceDiagram
    participant W1 as Writer 1
    participant W2 as Writer 2
    participant Q as ArrayQueue<br/>(capacity: N)
    participant R as Reader

    Note over W1,R: Multiple Writers Enqueue
    W1->>Q: write_value(data1)
    Q-->>W1: Ok(()) - pushed

    W2->>Q: write_value(data2)
    Q-->>W2: Ok(()) - pushed

    W1->>Q: write_value(data3)
    alt Queue Full
        Q-->>W1: Err(data) - rejected
    else Queue Has Space
        Q-->>W1: Ok(()) - pushed
    end

    Note over W1,R: Force Push (Overwrites)
    W2->>Q: force_push(data4)
    Note right of Q: Always succeeds<br/>(may drop oldest)

    Note over W1,R: Reader Dequeues (FIFO)
    R->>Q: read_queue()
    Q-->>R: Some(data1)

    R->>Q: read_queue()
    Q-->>R: Some(data2)

    R->>Q: read_queue()
    alt Queue Empty
        Q-->>R: None
    else Has Data
        Q-->>R: Some(data)
    end
```

## 2.3 MultiSlotPort MPSC Pattern

```mermaid
flowchart TB
    subgraph Producers["Multiple Producers"]
        P1["Component A<br/>Period Change Request"]
        P2["Component B<br/>Period Change Request"]
        P3["Component C<br/>Period Change Request"]
    end

    subgraph Queue["MultiSlotPort&lt;PeriodChangeRequest&gt;"]
        Q["Bounded Queue<br/>[Req1, Req2, Req3, ...]"]
    end

    subgraph Consumer["Single Consumer"]
        PM["PeriodManager<br/>Processes requests sequentially"]
    end

    P1 -->|"write_value()"| Q
    P2 -->|"write_value()"| Q
    P3 -->|"write_value()"| Q
    Q -->|"read_queue()"| PM

    style Producers fill:#FF5722,color:#fff
    style Queue fill:#2196F3,color:#fff
    style Consumer fill:#4CAF50,color:#fff
```

## 2.4 MultiSlotPort vs DataPort Comparison

```mermaid
flowchart TB
    subgraph DataPort["DataPort Pattern"]
        DP_W["1 Writer"] -->|"Shared Memory"| DP_D["Latest Value"]
        DP_D --> DP_R1["Reader 1"]
        DP_D --> DP_R2["Reader 2"]
        DP_D --> DP_R3["Reader N"]
    end

    subgraph MultiSlotPort["MultiSlotPort Pattern"]
        MSP_W1["Writer 1"] -->|"Queue"| MSP_Q["FIFO Buffer"]
        MSP_W2["Writer 2"] -->|"Queue"| MSP_Q
        MSP_W3["Writer N"] -->|"Queue"| MSP_Q
        MSP_Q --> MSP_R["1 Reader"]
    end

    style DataPort fill:#4CAF50,color:#fff
    style MultiSlotPort fill:#2196F3,color:#fff
```

---

# 3. ProcedureCall (RPC)

## 3.1 ProcedureCall Architecture

```mermaid
flowchart TB
    subgraph Client["Client Component"]
        STUB["StubManager&lt;CallArgs, ReturnArgs&gt;"]
        subgraph StubPorts["Stub Channels"]
            SW["writechannel<br/>DataPortWriter&lt;CallArgs&gt;"]
            SR["readchannel<br/>DataPortReader&lt;ReturnArgs&gt;"]
        end
    end

    subgraph Transport["Transport Layer (DataPorts)"]
        ARG_PORT["DataPort&lt;CallArgs&gt;<br/>Request Channel"]
        RES_PORT["DataPort&lt;ReturnArgs&gt;<br/>Response Channel"]
    end

    subgraph Server["Server Component"]
        HANDLER["ClientHandler&lt;CallArgs, ReturnArgs&gt;"]
        subgraph HandlerPorts["Handler Channels"]
            HR["readchannels[]<br/>Vec&lt;DataPortReader&lt;CallArgs&gt;&gt;"]
            HW["writechannels[]<br/>Vec&lt;DataPortWriter&lt;ReturnArgs&gt;&gt;"]
        end
    end

    SW -->|"write request"| ARG_PORT
    ARG_PORT -->|"read request"| HR
    HW -->|"write response"| RES_PORT
    RES_PORT -->|"read response"| SR

    style Client fill:#2196F3,color:#fff
    style Transport fill:#9E9E9E,color:#fff
    style Server fill:#4CAF50,color:#fff
```

## 3.2 ProcedureCall Sequence (RPC Flow)

```mermaid
sequenceDiagram
    participant C as Client Component
    participant SM as StubManager
    participant AP as DataPort<br/>(Args)
    participant RP as DataPort<br/>(Results)
    participant CH as ClientHandler
    participant S as Server Component

    Note over C,S: RPC: client.raise(5.0)

    C->>SM: dispatch(Raise{degree: 5.0})
    SM->>AP: writechannel.write_value(args)

    Note over CH: Server's run() loop
    CH->>AP: readchannels[i].is_ready()
    AP-->>CH: true
    CH->>AP: read_value()
    AP-->>CH: Some(Raise{degree: 5.0})

    CH->>S: handle() - calls parent.raise(5.0)
    S->>S: self.angle += 5.0
    S-->>CH: Ok(())

    CH->>RP: writechannels[i].write_value(Raise(Ok(())))
    CH->>AP: reset()

    Note over SM: Busy-wait for response
    SM->>RP: readchannel.is_ready()
    RP-->>SM: true
    SM->>RP: read_value()
    RP-->>SM: Some(Raise(Ok(())))
    SM->>RP: reset()
    SM-->>C: Raise(Ok(()))
```

## 3.3 ProcedureCall Multi-Client Pattern

```mermaid
flowchart TB
    subgraph Clients["Multiple Clients"]
        C1["FlightController<br/>StubManager"]
        C2["ManualControls<br/>StubManager"]
        C3["AutoPilot<br/>StubManager"]
    end

    subgraph Channels["Dedicated Channel Pairs"]
        subgraph CH1["Channel Pair 1"]
            AP1["Args Port 1"]
            RP1["Result Port 1"]
        end
        subgraph CH2["Channel Pair 2"]
            AP2["Args Port 2"]
            RP2["Result Port 2"]
        end
        subgraph CH3["Channel Pair 3"]
            AP3["Args Port 3"]
            RP3["Result Port 3"]
        end
    end

    subgraph Server["ElevatorActuator"]
        HANDLER["ClientHandler<br/>readchannels[3]<br/>writechannels[3]"]
        IMPL["raise(), lower(), get_angle()"]
    end

    C1 <-->|"RPC"| CH1
    C2 <-->|"RPC"| CH2
    C3 <-->|"RPC"| CH3

    CH1 <--> HANDLER
    CH2 <--> HANDLER
    CH3 <--> HANDLER

    HANDLER --> IMPL

    style Clients fill:#2196F3,color:#fff
    style Server fill:#4CAF50,color:#fff
```

## 3.4 ProcedureCall Listen Loop (Round-Robin)

```mermaid
flowchart TB
    subgraph ListenLoop["ClientHandler.listen() - Round Robin"]
        START["Start at idx"]
        CHECK["Check readchannels[idx].is_ready()"]
        READY{{"Ready?"}}
        HANDLE["Call handler(self, idx, idx, parent)"]
        NEXT["idx = (idx + 1) % n"]
        COUNT{{"checked < n?"}}
        DONE["Update self.idx for next call"]
    end

    START --> CHECK
    CHECK --> READY
    READY -->|Yes| HANDLE
    READY -->|No| NEXT
    HANDLE --> NEXT
    NEXT --> COUNT
    COUNT -->|Yes| CHECK
    COUNT -->|No| DONE

    style HANDLE fill:#4CAF50,color:#fff
```

## 3.5 ProcedureCall Type System

```mermaid
classDiagram
    class CallArgs {
        <<trait>>
        Clone
        Default
    }

    class ReturnArgs {
        <<trait>>
        Clone
        Default
    }

    class ElevatorActuatorInterfaceCallArgs {
        <<enum>>
        GetAngle
        Raise(degree: f32)
        Lower(degree: f32)
        None
    }

    class ElevatorActuatorInterfaceResultArgs {
        <<enum>>
        GetAngle(f32)
        Raise(Result~(), u8~)
        Lower(Result~(), u8~)
        None
    }

    class StubManager~T, R~ {
        +writechannel: DataPortWriter~T~
        +readchannel: DataPortReader~R~
        +dispatch(args: T) R
    }

    class ClientHandler~T, R~ {
        +readchannels: Vec~DataPortReader~T~~
        +writechannels: Vec~DataPortWriter~R~~
        +idx: usize
        +listen(handler, parent)
    }

    CallArgs <|.. ElevatorActuatorInterfaceCallArgs
    ReturnArgs <|.. ElevatorActuatorInterfaceResultArgs
    StubManager --> CallArgs : T
    StubManager --> ReturnArgs : R
    ClientHandler --> CallArgs : T
    ClientHandler --> ReturnArgs : R
```

## 3.6 Factory Pattern: create_new_manager

```mermaid
sequenceDiagram
    participant Main as main.rs
    participant CH as ClientHandler
    participant AP as DataPort&lt;Args&gt;
    participant RP as DataPort&lt;Results&gt;
    participant SM as StubManager

    Note over Main,SM: Connection Setup

    Main->>AP: DataPort::new(None)
    Main->>RP: DataPort::new(None)
    Main->>CH: ClientHandler::new()

    Main->>Main: create_new_manager(&mut CH, &AP, &RP)

    activate Main
    Main->>CH: add_connection(&AP, &RP)
    CH->>CH: readchannels.push(AP.reader())
    CH->>CH: writechannels.push(RP.writer())

    Main->>SM: StubManager::new(&AP, &RP)
    SM->>AP: writechannel = AP.writer()
    SM->>RP: readchannel = RP.reader()
    deactivate Main

    Main-->>Main: Return StubManager

    Note over Main,SM: Now Client has StubManager<br/>Server has ClientHandler<br/>Both share the same DataPorts
```

---

# 4. Comparison Summary

## 4.1 When to Use Each

```mermaid
flowchart TD
    START["Need Inter-Component<br/>Communication?"]

    Q1{{"Data streaming?<br/>(Latest value)"}}
    Q2{{"Multiple producers?"}}
    Q3{{"Need response?"}}

    DP["Use DataPort<br/>• Single writer<br/>• Multi reader<br/>• Shared memory"]
    MSP["Use MultiSlotPort<br/>• Multi writer<br/>• Single reader<br/>• FIFO queue"]
    PC["Use ProcedureCall<br/>• Request/Response<br/>• Type-safe RPC<br/>• Synchronous"]

    START --> Q1
    Q1 -->|"Yes"| DP
    Q1 -->|"No"| Q2
    Q2 -->|"Yes"| MSP
    Q2 -->|"No"| Q3
    Q3 -->|"Yes"| PC
    Q3 -->|"No"| DP

    style DP fill:#4CAF50,color:#fff
    style MSP fill:#2196F3,color:#fff
    style PC fill:#FF9800,color:#fff
```

## 4.2 Feature Comparison Table

```mermaid
flowchart TB
    subgraph Comparison["Communication Mechanism Comparison"]
        subgraph Headers[""]
            H1["Feature"]
            H2["DataPort"]
            H3["MultiSlotPort"]
            H4["ProcedureCall"]
        end

        subgraph Row1["Pattern"]
            R1F["Pattern"]
            R1D["1:N<br/>(Single Writer)"]
            R1M["N:1<br/>(Multi Writer)"]
            R1P["N:1<br/>(Multi Client)"]
        end

        subgraph Row2["Sync"]
            R2F["Synchronization"]
            R2D["RwLock +<br/>AtomicBool"]
            R2M["Lock-free<br/>ArrayQueue"]
            R2P["DataPort<br/>pairs"]
        end

        subgraph Row3["Data"]
            R3F["Data Handling"]
            R3D["Latest value<br/>(overwrite)"]
            R3M["FIFO queue<br/>(buffered)"]
            R3P["Request +<br/>Response"]
        end

        subgraph Row4["Use"]
            R4F["Use Case"]
            R4D["Sensor data<br/>streaming"]
            R4M["Event queue<br/>requests"]
            R4P["Remote method<br/>invocation"]
        end
    end

    style R1D fill:#4CAF50,color:#fff
    style R1M fill:#2196F3,color:#fff
    style R1P fill:#FF9800,color:#fff
    style R2D fill:#4CAF50,color:#fff
    style R2M fill:#2196F3,color:#fff
    style R2P fill:#FF9800,color:#fff
    style R3D fill:#4CAF50,color:#fff
    style R3M fill:#2196F3,color:#fff
    style R3P fill:#FF9800,color:#fff
    style R4D fill:#4CAF50,color:#fff
    style R4M fill:#2196F3,color:#fff
    style R4P fill:#FF9800,color:#fff
```

---

# 5. Complete System Example

## 5.1 Flight System Communication Map

```mermaid
flowchart TB
    subgraph AirDataSensor["AirDataSensor"]
        ADS_W1["alt_buf.writer()"]
        ADS_W2["air_buf.writer()"]
    end

    subgraph DataPorts["DataPort Connections"]
        ALT["DataPort&lt;f32&gt;<br/>altitude"]
        AIR["DataPort&lt;f32&gt;<br/>airspeed"]
        MSG["DataPort&lt;[char;30]&gt;<br/>message"]
    end

    subgraph FlightController["FlightController"]
        FC_R1["alt_buf.reader()"]
        FC_R2["air_buf.reader()"]
        FC_W["message_buf.writer()"]
        FC_STUB["actuator: StubManager"]
        FC_HANDLER["fc_if: ClientHandler"]
    end

    subgraph ElevatorActuator["ElevatorActuator"]
        EA_HANDLER["actuator_if: ClientHandler"]
    end

    subgraph ManualControls["ManualControls"]
        MC_R["message_buf.reader()"]
        MC_STUB1["actuator: StubManager"]
        MC_STUB2["control: StubManager"]
    end

    subgraph RPCChannels["ProcedureCall Channels"]
        RPC1["actuator_conn_fc<br/>(FC → EA)"]
        RPC2["actuator_conn_manual<br/>(MC → EA)"]
        RPC3["control<br/>(MC → FC)"]
    end

    %% DataPort flows
    ADS_W1 ==>|"write"| ALT
    ADS_W2 ==>|"write"| AIR
    ALT ==>|"read"| FC_R1
    AIR ==>|"read"| FC_R2
    FC_W ==>|"write"| MSG
    MSG ==>|"read"| MC_R

    %% RPC flows
    FC_STUB -.->|"dispatch"| RPC1
    RPC1 -.->|"handle"| EA_HANDLER
    MC_STUB1 -.->|"dispatch"| RPC2
    RPC2 -.->|"handle"| EA_HANDLER
    MC_STUB2 -.->|"dispatch"| RPC3
    RPC3 -.->|"handle"| FC_HANDLER

    style AirDataSensor fill:#4CAF50,color:#fff
    style FlightController fill:#2196F3,color:#fff
    style ElevatorActuator fill:#9C27B0,color:#fff
    style ManualControls fill:#FF9800,color:#fff
```

---

# 6. Thread Safety Guarantees

## 6.1 Memory Ordering

```mermaid
flowchart TB
    subgraph Ordering["Atomic Memory Ordering"]
        subgraph Writer["Writer Side"]
            W1["1. Acquire write lock"]
            W2["2. Write data"]
            W3["3. store(true, Release)"]
        end

        subgraph Reader["Reader Side"]
            R1["1. load(Acquire)"]
            R2["2. Acquire read lock"]
            R3["3. Read data"]
            R4["4. store(false, Release)"]
        end
    end

    W1 --> W2 --> W3
    R1 --> R2 --> R3 --> R4

    W3 -.->|"synchronizes-with"| R1

    style W3 fill:#FF5722,color:#fff
    style R1 fill:#4CAF50,color:#fff
```

## 6.2 Lock Hierarchy

```mermaid
flowchart TB
    subgraph Locks["Lock Types Used"]
        RW["RwLock&lt;T&gt;<br/>• Multiple readers OR<br/>• Single writer<br/>• std::sync"]

        ATOMIC["AtomicBool<br/>• Lock-free flag<br/>• Memory ordering<br/>• std::sync::atomic"]

        ARRAY["ArrayQueue&lt;T&gt;<br/>• Lock-free MPSC<br/>• Bounded buffer<br/>• crossbeam_queue"]
    end

    subgraph Usage["Used In"]
        DP_USE["DataPort"]
        MSP_USE["MultiSlotPort"]
    end

    RW --> DP_USE
    ATOMIC --> DP_USE
    ARRAY --> MSP_USE

    style RW fill:#4CAF50,color:#fff
    style ATOMIC fill:#2196F3,color:#fff
    style ARRAY fill:#FF9800,color:#fff
```

---

## Summary Table

| Connector | Pattern | Sync Mechanism | Data Handling | Primary Use Case |
|-----------|---------|----------------|---------------|------------------|
| **DataPort** | 1 Writer : N Readers | `RwLock` + `AtomicBool` | Latest value (overwrite) | Sensor data streaming |
| **MultiSlotPort** | N Writers : 1 Reader | Lock-free `ArrayQueue` | FIFO buffered queue | Event/request queuing |
| **ProcedureCall** | N Clients : 1 Server | Bidirectional `DataPort` pairs | Request → Response | Remote method invocation |

---

## Usage Notes

### Viewing Mermaid Diagrams
1. **GitHub/GitLab**: Renders automatically in markdown files
2. **VS Code**: Install "Markdown Preview Mermaid Support" extension
3. **Confluence**: Use Mermaid macro or paste into draw.io
4. **Online**: Use [Mermaid Live Editor](https://mermaid.live/)

### Recommended Diagrams for Presentation
- **Slide: Overview** → Use "Overview: Three Communication Mechanisms"
- **Slide: DataPort** → Use "1.1 Architecture" + "1.5 Multi-Reader Pattern"
- **Slide: MultiSlotPort** → Use "2.1 Architecture" + "2.3 MPSC Pattern"
- **Slide: ProcedureCall** → Use "3.1 Architecture" + "3.2 Sequence"
- **Slide: Comparison** → Use "4.1 When to Use Each"
- **Slide: System Example** → Use "5.1 Flight System Communication Map"
