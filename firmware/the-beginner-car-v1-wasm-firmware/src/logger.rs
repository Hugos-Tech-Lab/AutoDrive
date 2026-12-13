use std::sync::{
    Arc, Mutex,
    mpsc::{self, RecvTimeoutError, SyncSender},
};
use std::time::{Duration, Instant};

use esp_idf_svc::log::EspIdfLogger;
use log::{LevelFilter, Log, Metadata, Record};
use the_beginner_car_spi_protocol::LogMessage;

use crate::spawn_thread::spawn_thread;

const MAX_BUFFERED_LOGS: usize = 200;

enum LogCommand {
    Message(LogMessage),
    Flush(SyncSender<()>),
}

struct Logger {
    inner: EspIdfLogger<()>,
    sender: SyncSender<LogCommand>,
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

        let _ = self.sender.try_send(LogCommand::Message(message));

        self.inner.log(record);
    }

    fn flush(&self) {
        self.inner.flush();
    }
}

#[derive(Clone)]
pub struct LogBuffer {
    logs: Arc<Mutex<Vec<LogMessage>>>,
    sender: SyncSender<LogCommand>,
}

impl LogBuffer {
    pub fn shared_logs(&self) -> Arc<Mutex<Vec<LogMessage>>> {
        self.logs.clone()
    }

    /// Forces all pending logs in the channel to be moved into the shared `Vec` immediately.
    pub fn force_flush(&self) {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.sender.send(LogCommand::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv_timeout(Duration::from_millis(500));
        }
        log::logger().flush();
    }
}

pub fn init_logging() -> LogBuffer {
    let (sender, receiver) = mpsc::sync_channel(100);
    let logs = Arc::new(Mutex::new(Vec::with_capacity(MAX_BUFFERED_LOGS)));

    let logger = Box::leak(Box::new(Logger {
        inner: EspIdfLogger::new(()),
        sender: sender.clone(),
    }));

    log::set_logger(logger).expect("failed to initialize logger");
    log::set_max_level(LevelFilter::Debug);

    spawn_thread(c"flush_logs", 6, 4_096, {
        let logs = logs.clone();
        move || {
            let mut pending_logs = Vec::new();
            let mut last_flush = Instant::now();

            loop {
                let mut ack_to_notify = None;

                match receiver.recv_timeout(Duration::from_millis(100)) {
                    Ok(LogCommand::Message(log)) => pending_logs.push(log),
                    Ok(LogCommand::Flush(ack)) => {
                        ack_to_notify = Some(ack);
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => {
                        panic!("Log channel disconnected");
                    }
                }

                let timed_out = last_flush.elapsed() >= Duration::from_secs(1);

                if ack_to_notify.is_some() || (!pending_logs.is_empty() && timed_out) {
                    if !pending_logs.is_empty() {
                        let mut logs_guard = logs.lock().unwrap();

                        let overflow = (logs_guard.len() + pending_logs.len())
                            .saturating_sub(MAX_BUFFERED_LOGS);
                        if overflow > 0 {
                            logs_guard.drain(..overflow);
                        }
                        logs_guard.extend(pending_logs.drain(..));
                    }
                    last_flush = Instant::now();

                    if let Some(ack) = ack_to_notify {
                        let _ = ack.send(());
                    }
                }
            }
        }
    })
    .expect("failed to spawn flush_logs thread");

    LogBuffer { logs, sender }
}
