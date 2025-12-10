# Flight Control System - Mermaid Diagrams

This document contains various Mermaid diagrams for the CPOS Flight Control System example.

---

## 1. Component Architecture Diagram

```mermaid
flowchart TB
    subgraph Components["Flight Control System Components"]
        ADS["🛩️ AirDataSensor<br/><i>ActiveComponent</i><br/>Reads altitude & airspeed"]
        FC["⚙️ FlightController<br/><i>ActiveComponent</i><br/>Processes data & controls"]
        MC["🎮 ManualControls<br/><i>AsyncActiveComponent</i><br/>Pilot interface"]
        EA["🔧 ElevatorActuator<br/><i>ActiveComponent</i><br/>Controls elevator angle"]
    end

    subgraph DataPorts["DataPort Connections (Shared Memory)"]
        alt_buf[/"alt_buf<br/>f32"/]
        air_buf[/"air_buf<br/>f32"/]
        message_buf[/"message_buf<br/>[char; 30]"/]
    end

    subgraph RPCs["ProcedureCall Connections (RPC)"]
        actuator_rpc{{"ElevatorActuator<br/>Interface"}}
        fc_rpc{{"FlightController<br/>Interface"}}
    end

    %% DataPort connections
    ADS -->|writes| alt_buf
    ADS -->|writes| air_buf
    alt_buf -->|reads| FC
    air_buf -->|reads| FC
    FC -->|writes| message_buf
    message_buf -->|reads| MC

    %% RPC connections
    FC -->|raise/lower/getAngle| actuator_rpc
    MC -->|raise/lower/getAngle| actuator_rpc
    actuator_rpc -->|handles| EA

    MC -->|setRate/setIfDisplay| fc_rpc
    fc_rpc -->|handles| FC
```

---

## 2. System Architecture with Connection Types

```mermaid
flowchart LR
    subgraph Sensors["Sensors"]
        ADS["AirDataSensor"]
    end

    subgraph Control["Control Layer"]
        FC["FlightController"]
    end

    subgraph HumanInterface["Human Interface"]
        MC["ManualControls"]
    end

    subgraph Actuators["Actuators"]
        EA["ElevatorActuator"]
    end

    %% DataPort (solid lines)
    ADS ==>|"DataPort<f32><br/>altitude"| FC
    ADS ==>|"DataPort<f32><br/>airspeed"| FC
    FC ==>|"DataPort<[char;30]><br/>display"| MC

    %% RPC (dashed lines)
    FC -.->|"RPC: raise/lower"| EA
    MC -.->|"RPC: raise/lower"| EA
    MC -.->|"RPC: setRate"| FC

    style ADS fill:#4CAF50,color:#fff
    style FC fill:#2196F3,color:#fff
    style MC fill:#FF9800,color:#fff
    style EA fill:#9C27B0,color:#fff
```

---

## 3. Data Flow Sequence Diagram

```mermaid
sequenceDiagram
    participant ADS as AirDataSensor
    participant FC as FlightController
    participant EA as ElevatorActuator
    participant MC as ManualControls

    Note over ADS,MC: Normal Operation Cycle

    loop Every Period
        ADS->>ADS: update() - read sensors
        ADS->>FC: DataPort: altitude, airspeed

        FC->>FC: update() - calculate ideal angle
        FC->>EA: RPC: raise(adjusted_angle)
        EA-->>FC: Result<(), u8>
        FC->>MC: DataPort: display message

        MC->>MC: display_data() - write to panel.txt
    end

    Note over MC,FC: Manual Override

    MC->>FC: RPC: setRate(new_rate)
    FC-->>MC: Result<(), u8>

    MC->>EA: RPC: raise(degree)
    EA-->>MC: Result<(), u8>
```

---

## 4. Component Class Diagram

```mermaid
classDiagram
    class BasicComponent {
        <<trait>>
        +get_component_name() String
    }

    class ActiveComponent {
        <<trait>>
        +run() Result~(), u8~
    }

    class AsyncActiveComponent {
        <<trait>>
        +async_run() Result~(), u8~
        +async_task() Result~(), u8~
    }

    class AirDataSensor {
        -altitude: f32
        -airspeed: f32
        -sensor_if: AirDataSensorInterface
        +initialize(context) Self
        +update()
        +send()
    }

    class FlightController {
        -rate: u8
        -if_display: bool
        -fc_if: ClientHandler
        -actuator: StubManager
        +initialize(context) Self
        +update()
        +send()
    }

    class ElevatorActuator {
        -angle: f32
        -actuator_if: ClientHandler
        +initialize(context) Self
        +get_angle() f32
        +raise(degree) Result
        +lower(degree) Result
    }

    class ManualControls {
        -outstream: File
        -actuator: StubManager
        -control: StubManager
        +initialize(context) Self
        +display_data() Result
        +process_input()
    }

    BasicComponent <|-- AirDataSensor
    BasicComponent <|-- FlightController
    BasicComponent <|-- ElevatorActuator
    BasicComponent <|-- ManualControls

    ActiveComponent <|-- AirDataSensor
    ActiveComponent <|-- FlightController
    ActiveComponent <|-- ElevatorActuator
    AsyncActiveComponent <|-- ManualControls

    FlightController --> ElevatorActuator : RPC
    ManualControls --> ElevatorActuator : RPC
    ManualControls --> FlightController : RPC
    AirDataSensor --> FlightController : DataPort
    FlightController --> ManualControls : DataPort
```

---

## 5. Deployment / Thread View

```mermaid
flowchart TB
    subgraph Deployer["MultiThreadDeployer"]
        subgraph T1["Thread 1"]
            ADS["AirDataSensor<br/>(sync)"]
        end
        subgraph T2["Thread 2"]
            EA["ElevatorActuator<br/>(sync)"]
        end
        subgraph T3["Thread 3"]
            FC["FlightController<br/>(sync)"]
        end
        subgraph T4["Thread 4 (Async)"]
            MC["ManualControls<br/>(async)"]
        end
    end

    subgraph SharedMemory["Shared Memory (DataPorts)"]
        DP1["alt_buf"]
        DP2["air_buf"]
        DP3["message_buf"]
    end

    subgraph RPCChannels["RPC Channels"]
        RPC1["actuator_conn_fc"]
        RPC2["actuator_conn_manual"]
        RPC3["control"]
    end

    ADS -.-> DP1
    ADS -.-> DP2
    FC -.-> DP1
    FC -.-> DP2
    FC -.-> DP3
    MC -.-> DP3

    FC --> RPC1 --> EA
    MC --> RPC2 --> EA
    MC --> RPC3 --> FC
```

---

## 6. Simple High-Level Overview (Best for Slides)

```mermaid
flowchart LR
    subgraph Input["📡 Input"]
        ADS["AirDataSensor<br/>altitude, airspeed"]
    end

    subgraph Processing["🧠 Processing"]
        FC["FlightController<br/>compute adjustments"]
    end

    subgraph Output["✈️ Output"]
        EA["ElevatorActuator<br/>control surfaces"]
    end

    subgraph Pilot["👨‍✈️ Pilot"]
        MC["ManualControls<br/>override & monitor"]
    end

    ADS -->|"DataPort"| FC
    FC -->|"RPC"| EA
    FC -->|"DataPort"| MC
    MC -->|"RPC"| EA
    MC -->|"RPC"| FC

    style ADS fill:#4CAF50,color:#fff
    style FC fill:#2196F3,color:#fff
    style EA fill:#9C27B0,color:#fff
    style MC fill:#FF9800,color:#fff
```

---

## 7. Connection Legend

```mermaid
flowchart LR
    subgraph Legend["Connection Types"]
        A1["Component A"] ==>|"DataPort<br/>(Shared Memory)"| B1["Component B"]
        A2["Component C"] -.->|"ProcedureCall<br/>(RPC)"| B2["Component D"]
    end
```

---

## 8. RMS Scheduling View

```mermaid
gantt
    title Rate Monotonic Schedule - Flight Control System
    dateFormat X
    axisFormat %s

    section AirDataSensor
    Period 1 (10ms)    :active, ads1, 0, 2
    Period 2 (10ms)    :active, ads2, 10, 12
    Period 3 (10ms)    :active, ads3, 20, 22

    section FlightController
    Period 1 (20ms)    :active, fc1, 2, 5
    Period 2 (20ms)    :active, fc2, 22, 25

    section ManualControls
    Period 1 (50ms)    :active, mc1, 5, 8
```

---

## 9. CPOS Framework Layers

```mermaid
flowchart TB
    subgraph Application["Application Layer"]
        ADS["AirDataSensor"]
        FC["FlightController"]
        EA["ElevatorActuator"]
        MC["ManualControls"]
    end

    subgraph Framework["CPOS Framework"]
        subgraph Components["Component Traits"]
            BC["BasicComponent"]
            AC["ActiveComponent"]
            AAC["AsyncActiveComponent"]
        end

        subgraph Connectors["Connectors"]
            DP["DataPort<T>"]
            PC["ProcedureCall"]
            MSP["MultiSlotPort"]
        end

        subgraph Deployers["Deployers"]
            STD["SingleThreadDeployer"]
            MTD["MultiThreadDeployer"]
            ASTD["AsyncSingleThreadDeployer"]
            PMD["PreciseMultithreadDeployer"]
        end

        subgraph Scheduling["Scheduling"]
            RMS["RateMonotonicScheduler"]
            PM["PeriodManager"]
        end
    end

    subgraph OS["Operating System"]
        Linux["Linux (POSIX)"]
        Threads["pthreads"]
        Timers["timerfd / clock_gettime"]
    end

    Application --> Framework
    Framework --> OS
```

---

## 10. Period Management Flow

```mermaid
flowchart TD
    subgraph Request["Period Change Request"]
        REQ["Component requests<br/>new period"]
    end

    subgraph Analysis["Schedulability Analysis"]
        GET["Get all component<br/>periods & exec times"]
        HARM["Calculate harmonic<br/>periods"]
        SCHED["Test schedulability<br/>U ≤ bound"]
    end

    subgraph Decision["Decision"]
        CHECK{{"Schedulable?"}}
        APPLY["Apply new periods"]
        REJECT["Reject request"]
    end

    subgraph Notify["Notification"]
        NOTIFY["Notify all components<br/>of period changes"]
    end

    REQ --> GET
    GET --> HARM
    HARM --> SCHED
    SCHED --> CHECK
    CHECK -->|Yes| APPLY
    CHECK -->|No| REJECT
    APPLY --> NOTIFY

    style APPLY fill:#4CAF50,color:#fff
    style REJECT fill:#f44336,color:#fff
```

---

## Summary Table

| Component | Type | Period | Priority | Connections |
|-----------|------|--------|----------|-------------|
| **AirDataSensor** | ActiveComponent | 10ms | 1 (highest) | DataPort OUT: altitude, airspeed |
| **FlightController** | ActiveComponent | 20ms | 2 | DataPort IN: altitude, airspeed<br/>DataPort OUT: message<br/>RPC OUT: ElevatorActuator<br/>RPC IN: ManualControls |
| **ElevatorActuator** | ActiveComponent | - | 3 | RPC IN: FlightController, ManualControls |
| **ManualControls** | AsyncActiveComponent | 50ms | 4 (lowest) | DataPort IN: message<br/>RPC OUT: FlightController, ElevatorActuator |

---

## Usage Notes

### Viewing Mermaid Diagrams

1. **GitHub/GitLab**: Renders automatically in markdown files
2. **VS Code**: Install "Markdown Preview Mermaid Support" extension
3. **Confluence**: Use Mermaid macro or paste into draw.io
4. **Online**: Use [Mermaid Live Editor](https://mermaid.live/)
5. **Export to PNG/SVG**: Use Mermaid CLI (`mmdc`) or online editor

### Recommended Diagrams for Presentation

- **Slide: System Overview** → Use Diagram #6 (Simple High-Level Overview)
- **Slide: Architecture Details** → Use Diagram #2 (System Architecture with Connection Types)
- **Slide: Data Flow** → Use Diagram #3 (Sequence Diagram)
- **Slide: Class Structure** → Use Diagram #4 (Class Diagram)
- **Slide: Deployment** → Use Diagram #5 (Thread View)
- **Slide: RMS Scheduling** → Use Diagram #8 (Gantt Chart)
- **Slide: Framework Layers** → Use Diagram #9 (CPOS Framework Layers)
- **Slide: Period Management** → Use Diagram #10 (Period Management Flow)
