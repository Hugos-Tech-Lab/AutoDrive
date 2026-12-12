use std::sync::mpsc::{self, Receiver, SyncSender};

use esp_idf_svc::log::EspIdfLogger;
use log::{LevelFilter, Log, Metadata, Record};
use the_beginner_car_spi_protocol::LogMessage;

use std::cell::RefCell;

struct Logger {
    inner: EspIdfLogger<()>,
    sender: SyncSender<LogMessage>,
}

impl Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        self.inner.enabled(metadata)
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        // TODO: add level
        // let level = match record.level() {
        //     log::Level::Error => LogLevel::Error,
        //     log::Level::Warn => LogLevel::Warn,
        //     log::Level::Info => LogLevel::Info,
        //     log::Level::Debug => LogLevel::Debug,
        //     log::Level::Trace => LogLevel::Trace,
        // };

        let message = LogMessage {
            // level,
            message: record.args().to_string(),
        };

        let _ = self.sender.try_send(message);

        self.inner.log(record);
    }

    fn flush(&self) {
        self.inner.flush();
    }
}

pub fn init_logging() -> Receiver<LogMessage> {
    let (sender, receiver) = mpsc::sync_channel(100);

    let logger = Box::leak(Box::new(Logger {
        inner: EspIdfLogger::new(()),
        sender: sender.clone(),
    }));

    log::set_logger(logger).expect("failed to initialize logger");
    log::set_max_level(LevelFilter::Debug);

    receiver
}
