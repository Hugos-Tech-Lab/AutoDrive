use std::{
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

use log::warn;
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};
use the_beginner_car_tcp_protocol::{
    LogComponentOrigin, LogLevel, LogMessage, TheBeginnerCarOutgoingMessages,
};

use crate::{edge_connection::tcp_server::TcpServer, runtime_mcu_connection::RuntimeMcuConnection};

enum LogCommand {
    Flush(mpsc::SyncSender<()>),
}

#[derive(Debug, Clone)]
pub struct LogManager {
    command_tx: mpsc::Sender<LogCommand>,
    run_uuid: Arc<Mutex<Option<String>>>,
}

impl LogManager {
    pub fn new(
        edge_connection: TcpServer,
        runtime_mcu_connection: RuntimeMcuConnection,
        local_log_receiver: mpsc::Receiver<LogMessage>,
    ) -> Self {
        let (command_tx, command_rx) = mpsc::channel();
        let run_uuid = Arc::new(Mutex::new(None));

        std::thread::Builder::new()
            .name("log_manager_worker".to_string())
            .stack_size(8 * 1024)
            .spawn({
                let run_uuid = run_uuid.clone();
                move || {
                    Self::worker_loop(
                        local_log_receiver,
                        command_rx,
                        run_uuid,
                        edge_connection,
                        runtime_mcu_connection,
                    )
                }
            })
            .unwrap();

        Self {
            command_tx,
            run_uuid,
        }
    }

    fn worker_loop(
        local_log_receiver: mpsc::Receiver<LogMessage>,
        command_rx: mpsc::Receiver<LogCommand>,
        run_uuid: Arc<Mutex<Option<String>>>,
        edge_connection: TcpServer,
        runtime_mcu_connection: RuntimeMcuConnection,
    ) {
        let mut pending_logs: Vec<LogMessage> = Vec::new();
        let mut last_flush = Instant::now();

        loop {
            match local_log_receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(mut log) => {
                    log.run_uuid = run_uuid.lock().unwrap().clone();
                    pending_logs.push(log);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    panic!("local_log_receiver disconnected");
                }
            }

            let explicit_ack = match command_rx.try_recv() {
                Ok(LogCommand::Flush(ack_tx)) => Some(ack_tx),
                Err(_) => None,
            };

            if explicit_ack.is_some() || last_flush.elapsed() >= Duration::from_secs(1000) {
                while let Ok(mut log) = local_log_receiver.try_recv() {
                    log.run_uuid = run_uuid.lock().unwrap().clone();
                    pending_logs.push(log);
                }

                Self::pull_runner_mcu_logs(&runtime_mcu_connection, &run_uuid, &mut pending_logs);

                for log in pending_logs.drain(..) {
                    dbg!(&log);
                    edge_connection.send(TheBeginnerCarOutgoingMessages::Log { log });
                }

                last_flush = Instant::now();

                if let Some(ack_tx) = explicit_ack {
                    let _ = ack_tx.send(());
                }
            }
        }
    }

    fn pull_runner_mcu_logs(
        runtime_mcu_connection: &RuntimeMcuConnection,
        run_uuid: &Arc<Mutex<Option<String>>>,
        pending_logs: &mut Vec<LogMessage>,
    ) {
        match runtime_mcu_connection.send(RequestToHardware::FlushLogs) {
            Ok(ResponseFromHardware::Logs { logs }) => {
                let current_uuid = run_uuid.lock().unwrap().clone();
                for log in logs {
                    let level = match log.level {
                        the_beginner_car_spi_protocol::LogLevel::Debug => LogLevel::Debug,
                        the_beginner_car_spi_protocol::LogLevel::Info => LogLevel::Info,
                        the_beginner_car_spi_protocol::LogLevel::Warn => LogLevel::Warn,
                        the_beginner_car_spi_protocol::LogLevel::Error => LogLevel::Error,
                        the_beginner_car_spi_protocol::LogLevel::Trace => LogLevel::Trace,
                    };

                    pending_logs.push(LogMessage {
                        component_origin: LogComponentOrigin::RunnerMcu,
                        level,
                        message: log.message,
                        run_uuid: current_uuid.clone(),
                    });
                }
            }
            Ok(_) => warn!("unexpected response from Runner MCU during log flush"),
            Err(_) => warn!("failed to get log flush response from Runner MCU"),
        }
    }

    /// Blocks to flush Core MCU and Runner MCU logs queued prior to this call
    pub fn flush_logs(&self) {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.command_tx.send(LogCommand::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv();
        }
    }

    pub fn set_auto_script_run_uuid(&self, new_uuid: Option<String>) {
        self.flush_logs();
        *self.run_uuid.lock().unwrap() = new_uuid;
    }
}
