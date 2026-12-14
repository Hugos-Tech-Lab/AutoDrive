use std::{sync::mpsc::SyncSender, time::Duration};

use common_firmware::spi_master::SpiMaster;
use esp_idf_hal::{
    gpio::{AnyIOPin, Input, Output, PinDriver},
    spi::SpiAnyPins,
};
use log::info;
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};

use crate::HardwareMessage;

// Represents the "one" way direction to the runtime MCU.
// "one" way means we can message the runtime and it CAN respond, but
// it cannot initiate a message on its own.
#[derive(Debug, Clone)]
pub struct RuntimeMcuConnection {
    hardware_sender: SyncSender<HardwareMessage>,
}

impl RuntimeMcuConnection {
    pub fn new<SPI: SpiAnyPins + 'static>(
        spi: SPI,
        a_sclk: AnyIOPin<'static>,
        b_mosi: AnyIOPin<'static>,
        c_miso: AnyIOPin<'static>,
        d_slave_ready_pin: PinDriver<'static, Input>,
        e_cs: AnyIOPin<'static>,
        f_master_has_transaction_pin: PinDriver<'static, Output>,
    ) -> Self {
        let (hardware_sender, hardware_receiver) =
            std::sync::mpsc::sync_channel::<HardwareMessage>(100);

        std::thread::Builder::new()
            .name("runtime_mcu_connection".into())
            .stack_size(16 * 1024)
            .spawn(move || {
                let mut spi = SpiMaster::new(
                    // TODO: cleanup this similar to SpiSlave.
                    spi,
                    a_sclk,
                    b_mosi,
                    c_miso,
                    d_slave_ready_pin,
                    e_cs,
                    f_master_has_transaction_pin,
                    5_000_000,
                )
                .unwrap();

                loop {
                    match hardware_receiver.recv() {
                        Ok(message) => {
                            let res: Result<ResponseFromHardware, anyhow::Error> =
                                spi.send_request(&message.request);

                            let _ = message.response_tx.send(res);

                            // Yield at least 1 FreeRTOS tick so IDLE (priority 0) can reset
                            // task_wdt even if callers flood the channel with back-to-back requests.
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        Err(err) => {
                            info!("Hardware receiver closed: {:?}", err);
                            break;
                        }
                    }
                }
            })
            .unwrap();

        Self { hardware_sender }
    }

    pub fn send(&self, message: RequestToHardware) -> Result<ResponseFromHardware, ()> {
        let (sender, receiver) =
            std::sync::mpsc::sync_channel::<Result<ResponseFromHardware, anyhow::Error>>(1);

        if let Err(e) = self.hardware_sender.send(HardwareMessage {
            request: message,
            response_tx: sender,
        }) {
            log::error!("Failed to queue hardware message: {e}");
            return Err(());
        }

        // TODO: perhaps move timeout above
        let response = match receiver.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(response)) => response,
            Ok(Err(e)) => {
                log::error!("{e}");
                return Err(()); // TODO: return error
            }
            Err(e) => {
                log::error!("{e}");
                return Err(()); // TODO: return error
            }
        };

        Ok(response)
    }
}
