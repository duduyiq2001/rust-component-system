mod components;
mod helpers;
use crate::components::{
    AirDataSensor::AirDataSensor, AirDataSensor::AirDataSensorContext,
    ElevatorActuator::ElevatorActuator, ElevatorActuator::ElevatorActuatorContext,
    ElevatorActuator::ElevatorActuatorInterfaceCallArgs,
    ElevatorActuator::ElevatorActuatorInterfaceResultArgs, FlightController::FlightController,
    FlightController::FlightControllerContext, FlightController::FlightControllerInterfaceCallArgs,
    FlightController::FlightControllerInterfaceResultArgs, ManualControls::ManualControls,
    ManualControls::ManualControlsContext,
};
use component_core::libs::connector::DataPort::{DataPort, DataPortReader, DataPortWriter};
use component_core::libs::connector::ProcedureCall::{
    create_new_manager, CallArgs, ClientHandler, ReturnArgs, StubManager,
};
use helpers::utilities::increment_time;
use std::sync::Arc;

use component_core::utilities::deployer::{
    AsyncSingleThreadDeployer::AsyncSingleThreadDeployer, BasicDeployer::BasicDeployer,
};
use tokio;
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // initialization

    // initialize all connections
    /**
     * note naming connection for all dataport connections or rpc connections:
     * instance_name_connector_name
     */
    // all dataports
    // FlightController <-- AirDataSensor
    println!("start initialization");
    let sensor_inst_alt_buf: DataPort<f32> = DataPort::<f32>::new(0.0);
    let sensor_inst_air_buf: DataPort<f32> = DataPort::<f32>::new(0.0);
    // ManualControls <-- FlightController
    let fc_inst_message_buf: DataPort<[char; 30]> = DataPort::<[char; 30]>::new(['\0'; 30]);

    // all rpcs

    // create all client handlers, one client handler per faucet
    // ElevatorActuatorInterface

    // name_of_the_interface_handler
    let mut actuator_if_handler = ClientHandler::<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs,
    >::new();
    // FlightController --> ElevatorActuator
    // DataPorts   connectionname_port
    let actuator_conn_fc_param_port: DataPort<ElevatorActuatorInterfaceCallArgs> =
        DataPort::<ElevatorActuatorInterfaceCallArgs>::new(ElevatorActuatorInterfaceCallArgs::None);
    let actuator_conn_fc_result_port: DataPort<ElevatorActuatorInterfaceResultArgs> =
        DataPort::<ElevatorActuatorInterfaceResultArgs>::new(
            ElevatorActuatorInterfaceResultArgs::None,
        );

    // connection_name
    let actuator_conn_fc = create_new_manager::<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs,
    >(
        &mut actuator_if_handler,
        &actuator_conn_fc_param_port,
        &actuator_conn_fc_result_port,
    );
    // ManualControls --> ElevatorActuator
    let actuator_conn_manual_param_port: DataPort<ElevatorActuatorInterfaceCallArgs> =
        DataPort::<ElevatorActuatorInterfaceCallArgs>::new(ElevatorActuatorInterfaceCallArgs::None);
    let actuator_conn_manual_result_port: DataPort<ElevatorActuatorInterfaceResultArgs> =
        DataPort::<ElevatorActuatorInterfaceResultArgs>::new(
            ElevatorActuatorInterfaceResultArgs::None,
        );
    // connection_name
    let actuator_conn_manual = create_new_manager::<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs,
    >(
        &mut actuator_if_handler,
        &actuator_conn_fc_param_port,
        &actuator_conn_fc_result_port,
    );
    // FlightControllerInterface

    // name_of_the_interface_handler
    let mut fc_if_handler = ClientHandler::<
        FlightControllerInterfaceCallArgs,
        FlightControllerInterfaceResultArgs,
    >::new();
    // ManualControls --> FlightController
    // DataPorts   connectionname_port\
    let control_param_port =
        DataPort::<FlightControllerInterfaceCallArgs>::new(FlightControllerInterfaceCallArgs::None);
    let control_result_port = DataPort::<FlightControllerInterfaceResultArgs>::new(
        FlightControllerInterfaceResultArgs::None,
    );
    // name of the connection
    let control = create_new_manager(
        &mut fc_if_handler,
        &control_param_port,
        &control_result_port,
    );

    // create all context
    let sensor_inst_context = AirDataSensorContext {
        altitute: 0.0,
        airspeed: 0.0,
        alt_buf: &sensor_inst_alt_buf,
        air_buf: &sensor_inst_air_buf,
    };

    let actuator_inst_context = ElevatorActuatorContext {
        angle: 0.0,
        actuator_if: actuator_if_handler,
    };

    let fc_inst_context = FlightControllerContext {
        rate: 3, //every 3 seconds
        if_display: true,
        fc_if: fc_if_handler,
        message_buf: &fc_inst_message_buf,
        alt_buf: &sensor_inst_alt_buf,
        air_buf: &sensor_inst_air_buf,
        actuator: actuator_conn_fc,
    };

    let manual_inst_context = ManualControlsContext {
        filename: "panel.txt".to_string(),
        actuator: actuator_conn_manual,
        message_buf: &fc_inst_message_buf,
        control,
    };
    // initialize all components
    let mut sensor_inst = AirDataSensor::initialize(sensor_inst_context);
    let mut actuator_inst = ElevatorActuator::initialize(actuator_inst_context);
    let mut fc_inst = FlightController::initialize(fc_inst_context);
    let mut manual_inst = Arc::new(ManualControls::initialize(manual_inst_context));

    // configuration
    // loading config files and load different attributes values
    // or other things like priority
    // can load deployment config as well

    // deployment
    println!("initialization complete!");
    let mut deployer = AsyncSingleThreadDeployer::new();
    deployer.add_sync_component(Box::new(sensor_inst));
    deployer.add_sync_component(Box::new(actuator_inst));
    deployer.add_sync_component(Box::new(fc_inst));
    deployer.add_async_component(manual_inst);
    deployer.add_callback(Box::new(increment_time));
    // deploy
    &mut deployer.deploy();
}
