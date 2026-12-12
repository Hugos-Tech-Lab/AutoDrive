use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

use log::warn;
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};
use the_beginner_car_tcp_protocol::{
    LogComponentOrigin, LogLevel, LogMessage, TheBeginnerCarOutgoingMessages,
};

use crate::{edge_connection::tcp_server::TcpServer, runtime_mcu_connection::RuntimeMcuConnection};

#[derive(Default, Debug, Clone)]
pub struct LocalPendingLogs {
    logs: Vec<LogMessage>,
    run_uuid: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LogManager {
    edge_connection: TcpServer,
    runtime_mcu_connection: RuntimeMcuConnection,
    local_pending_logs: Arc<Mutex<LocalPendingLogs>>,
}

impl LogManager {
    pub fn new(
        edge_connection: TcpServer,
        runtime_mcu_connection: RuntimeMcuConnection,
        local_log_receiver: mpsc::Receiver<LogMessage>,
    ) -> Self {
        let local_pending_logs: Arc<Mutex<LocalPendingLogs>> =
            Arc::new(Mutex::new(LocalPendingLogs::default()));

        std::thread::Builder::new()
            .stack_size(2_000)
            .name("flush_core_mcu_logs".to_string())
            .spawn({
                let edge_connection = edge_connection.clone();
                let local_pending_logs = local_pending_logs.clone();
                move || {
                    Self::flush_core_mcu_logs_thread(
                        local_log_receiver,
                        local_pending_logs,
                        edge_connection,
                    )
                }
            })
            .unwrap();

        std::thread::Builder::new()
            .name("flush_runner_mcu_logs".to_string())
            .stack_size(4 * 1000)
            .spawn({
                let runtime_mcu_connection = runtime_mcu_connection.clone();
                let local_pending_logs = local_pending_logs.clone();
                move || {
                    loop {
                        let response = runtime_mcu_connection.send(RequestToHardware::FlushLogs);

                        let Ok(response) = response else {
                            warn!("failed to get response");
                            continue;
                        };

                        match response {
                            ResponseFromHardware::Logs { logs } => {
                                for mut log in logs {
                                    let mut local_pending_logs_lock =
                                        local_pending_logs.lock().unwrap();
                                    let run_uuid = local_pending_logs_lock.run_uuid.clone();

                                    local_pending_logs_lock.logs.push(LogMessage {
                                        component_origin: LogComponentOrigin::RunnerMcu,
                                        level: LogLevel::Info,
                                        message: log.message,
                                        run_uuid,
                                    });
                                }
                            }
                            _ => {
                                print!("unexpected response")
                            }
                        }

                        thread::sleep(Duration::from_secs(1));
                    }
                }
            })
            .unwrap();

        Self {
            edge_connection,
            local_pending_logs,
            runtime_mcu_connection,
        }
    }

    pub fn flush_core_mcu_logs_thread(
        local_log_receiver: mpsc::Receiver<LogMessage>,
        local_pending_logs: Arc<Mutex<LocalPendingLogs>>,
        edge_connection: TcpServer,
    ) {
        let mut last_flush = std::time::Instant::now();
        loop {
            match local_log_receiver.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(mut log) => {
                    let mut local_pending_logs_lock = local_pending_logs.lock().unwrap();
                    log.run_uuid = local_pending_logs_lock.run_uuid.clone();
                    local_pending_logs_lock.logs.push(log);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    dbg!();
                    panic!();
                }
            }
            if last_flush.elapsed() >= std::time::Duration::from_secs(1) {
                let mut local_pending_logs_lock = local_pending_logs.lock().unwrap();
                for log in local_pending_logs_lock.logs.drain(..) {
                    edge_connection.send(TheBeginnerCarOutgoingMessages::Log { log });
                }
                last_flush = std::time::Instant::now();
            }
        }
    }

    pub fn set_auto_script_run_uuid(&self, run_uuid: Option<String>) {
        let mut local_pending_logs_lock = self.local_pending_logs.lock().unwrap();
        local_pending_logs_lock.run_uuid = run_uuid;
    }

    // pub fn flush_logs(local_logs: Arc<Mutex<Vec<LogMessage>>>) {
    //     //
    // }
}
