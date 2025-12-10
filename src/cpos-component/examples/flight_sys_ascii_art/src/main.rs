mod components;
mod helpers;
use crate::components::{
    AirDataSensor::AirDataSensor, AirDataSensor::AirDataSensorContext, AsciiDisplay::AsciiDisplay,
    AsciiDisplay::AsciiDisplayContext, ElevatorActuator::ElevatorActuator,
    ElevatorActuator::ElevatorActuatorContext, ElevatorActuator::ElevatorActuatorInterfaceCallArgs,
    ElevatorActuator::ElevatorActuatorInterfaceResultArgs, FlightController::FlightController,
    FlightController::FlightControllerContext, ManualControls::ManualControls,
    ManualControls::ManualControlsContext,
};
use component_core::libs::connector::DataPort::DataPort;
use component_core::libs::connector::ProcedureCall::{create_new_manager, ClientHandler};
use std::sync::Arc;

use component_core::utilities::deployer::{
    BasicDeployer::BasicDeployer, MultiThreadDeployer::MultiThreadDeployer,
};
use helpers::utilities::increment_time;

fn main() {
    // initialization

    // initialize all connections
    /*
     * note naming connection for all dataport connections or rpc connections:
     * instance_name_connector_name
     */
    // all dataports
    // FlightController <-- AirDataSensor
    let sensor_inst_alt_buf: DataPort<f32> = DataPort::<f32>::new(0.0);
    let sensor_inst_air_buf: DataPort<f32> = DataPort::<f32>::new(0.0);
    // AsciiDisplay <-- FlightController
    let fc_inst_message_buf: DataPort<[char; 50]> = DataPort::<[char; 50]>::new(['\0'; 50]);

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
        &actuator_conn_manual_param_port,
        &actuator_conn_manual_result_port,
    );

    // create all context
    let sensor_inst_context = AirDataSensorContext {
        altitute: 0.0,
        airspeed: 0.0,
        alt_buf: &sensor_inst_alt_buf,
        alr_buf: &sensor_inst_air_buf,
    };

    let actuator_inst_context = ElevatorActuatorContext {
        angle: 0.0,
        actuator_if: actuator_if_handler,
    };

    let fc_inst_context = FlightControllerContext {
        message_buf: &fc_inst_message_buf,
        alt_buf: &sensor_inst_alt_buf,
        air_buf: &sensor_inst_air_buf,
        actuator: actuator_conn_fc,
    };

    let manual_inst_context = ManualControlsContext {
        actuator: actuator_conn_manual,
    };

    let display_inst_context = AsciiDisplayContext {
        message_buf: &fc_inst_message_buf,
        sensor_alt_buf: &sensor_inst_alt_buf,
        sensor_air_buf: &sensor_inst_air_buf,
    };

    // initialize all components
    let sensor_inst = AirDataSensor::initialize(sensor_inst_context);
    let actuator_inst = ElevatorActuator::initialize(actuator_inst_context);
    let fc_inst = FlightController::initialize(fc_inst_context);
    let manual_inst = Arc::new(ManualControls::initialize(manual_inst_context));
    let display_inst = Arc::new(AsciiDisplay::initialize(display_inst_context));

    // configuration
    // loading config files and load different attributes values
    // or other things like priority
    // can load deployment config as well

    // deployment
    let mut deployer = MultiThreadDeployer::new();
    deployer.add_sync_component(Box::new(sensor_inst));
    deployer.add_sync_component(Box::new(actuator_inst));
    deployer.add_sync_component(Box::new(fc_inst));
    deployer.add_async_component(manual_inst);
    deployer.add_async_component(display_inst);
    deployer.add_callback(Box::new(increment_time));
    // deploy
    deployer.deploy();
}
