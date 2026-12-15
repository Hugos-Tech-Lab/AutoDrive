use std::{
    sync::{Arc, Mutex},
    thread::JoinHandle,
};

use common_firmware::spi_slave::{BufferStealer, RequestFamily, SpiSlave, SpiSlaveHardware};
use esp_idf_svc::hal::{
    delay::FreeRtos,
    gpio::{InputPin, OutputPin},
};
use log::info;
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};

use crate::{
    auto_script::{AutoScript, atomic_auto_script_state::AtomicAutoScriptState},
    health::Health,
    logger::LogBuffer,
    spawn_thread::spawn_thread,
    the_beginner_car_hardware::TheBeginnerCarHardware,
    uptime_in_ms::uptime_in_ms,
};

struct HardwareRequestFamily;

impl RequestFamily for HardwareRequestFamily {
    type Request<'de> = RequestToHardware<'de>;
}

pub struct ServerSpi {
    pub handle: JoinHandle<()>,
}

impl ServerSpi {
    pub fn new<
        SCLK: InputPin + 'static,
        SDI: InputPin + 'static,
        SDO: OutputPin + 'static,
        SRDY: OutputPin + 'static,
        CS: InputPin + 'static,
        MRDY: InputPin + 'static,
    >(
        hardware: SpiSlaveHardware<SCLK, SDI, SDO, SRDY, CS, MRDY>,
        the_beginner_car: Arc<TheBeginnerCarHardware>,
        auto_script: Arc<AutoScript>,
        log_buffer: LogBuffer,
        auto_script_state: Arc<AtomicAutoScriptState>,
    ) -> anyhow::Result<Self> {
        let handle = spawn_thread(c"server_spi_incoming_messages", 5, 12_000, move || {
            let mut spi = SpiSlave::new(hardware).unwrap();
            let mut run_uuid: String = "".to_string();
            spi.listen::<HardwareRequestFamily, _, _, _>(|request, stealer| {
                Self::handle_request(
                    request,
                    stealer,
                    &the_beginner_car,
                    &auto_script,
                    &log_buffer,
                    auto_script_state.clone(),
                    &mut run_uuid,
                )
            });
        })?;

        Ok(Self { handle })
    }

    fn handle_request<'de>(
        request: RequestToHardware<'de>,
        stealer: BufferStealer<'de>,
        the_beginner_car: &Arc<TheBeginnerCarHardware>,
        auto_script: &Arc<AutoScript>,
        log_buffer: &LogBuffer,
        auto_script_state: Arc<AtomicAutoScriptState>,
        current_run_uuid: &mut String,
    ) -> (ResponseFromHardware, Option<impl FnOnce(Vec<u8>) + use<>>) {
        // dbg!(&request);

        // TODO: Update how often GetAutoScriptState AND GetWheelEncoderCounts make requests (it's a lot atm... :( .. )

        match request {
            RequestToHardware::LightOn => println!("LightOn"),
            RequestToHardware::LightOff => println!("LightOff"),
            RequestToHardware::FlushLogs => {
                log_buffer.force_flush();
                let logs = log_buffer.shared_logs();

                let logs = {
                    let mut logs = logs.lock().unwrap();
                    std::mem::take(&mut *logs)
                };

                return (ResponseFromHardware::Logs { logs }, None);
            }
            RequestToHardware::NotifyPositionFromCamera { position } => {
                the_beginner_car.notify_position_from_camera(position);
            }
            RequestToHardware::NotifyBatteryReadings { voltage } => {
                the_beginner_car.notify_battery_reading(voltage);
            }
            RequestToHardware::NotifyIrSensorReadings { readings } => {
                //
            }
            RequestToHardware::RunAutoScript { run_uuid, data } => {
                *current_run_uuid = run_uuid.to_string();
                info!("run auto script");

                stealer.steal_subslice(data);
                let auto_script = Arc::clone(auto_script);
                let callback = move |owned_data: Vec<u8>| match auto_script.run(owned_data) {
                    Ok(_) => {}
                    Err(err) => log::error!("{}", err),
                };

                return (ResponseFromHardware::Ok, Some(callback));
            }
            RequestToHardware::StopAutoScript => {
                if auto_script.is_running() {
                    dbg!("was running and cancelled");
                    auto_script.cancel()
                }
            } // TODO: RENAME TO CANCEL AutoScript
            RequestToHardware::EmergencyStop {
                heading_decidegrees: _,
            } => {
                if auto_script.is_running() {
                    auto_script.cancel();
                    the_beginner_car.wheel_left().motor().set_pwm(-127);
                    the_beginner_car.wheel_right().motor().set_pwm(-127);
                    FreeRtos::delay_ms(1000);
                    the_beginner_car.wheel_left().motor().set_pwm(0);
                    the_beginner_car.wheel_right().motor().set_pwm(0);
                }
            }

            RequestToHardware::Uptime => {
                return (ResponseFromHardware::Uptime { ms: uptime_in_ms() }, None);
            }
            RequestToHardware::GetAutoScriptState => {
                return (
                    ResponseFromHardware::AutoScriptRunnerState {
                        run_uuid: current_run_uuid.to_string(),
                        state: auto_script_state.load(),
                    },
                    None,
                );
            }
            RequestToHardware::GetWheelEncoderCounts => {
                return (
                    ResponseFromHardware::WheelEncoderCounts {
                        left_wheel: the_beginner_car
                            .wheel_left()
                            .tachometer()
                            .get_total_pulses(),
                        right_wheel: the_beginner_car
                            .wheel_right()
                            .tachometer()
                            .get_total_pulses(),
                    },
                    None,
                );
            }
            RequestToHardware::NotifyOfficialPosition { position } => {
                the_beginner_car.set_official_position(position);
            }
        }

        // pin.set_color(3, 20, 3);
        (ResponseFromHardware::Ok, None)
    }
}
