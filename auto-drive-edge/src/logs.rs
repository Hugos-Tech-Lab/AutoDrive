use std::sync::Arc;

use auto_drive_edge_protocol::{
    auto_script_lifecycle::StopReason, log_component_origin::LogComponentOrigin,
    log_level::LogLevel, log_message::LogMessage,
};
use futures_util::{
    Stream, StreamExt,
    stream::{self},
};

use log::warn;
use tokio::{
    sync::{
        RwLock,
        broadcast::{self},
    },
    task,
};
use tokio_stream::wrappers::{BroadcastStream, errors::BroadcastStreamRecvError};

#[derive(Debug)]
pub struct Logs {
    history: Arc<RwLock<Vec<LogMessage>>>,
    live: broadcast::Receiver<LogMessage>,
    sender: Option<broadcast::Sender<LogMessage>>,
}

impl Clone for Logs {
    fn clone(&self) -> Self {
        Self {
            history: self.history.clone(),
            live: self.live.resubscribe(),
            sender: self.sender.clone(),
        }
    }
}

impl Default for Logs {
    fn default() -> Self {
        Logs::new()
    }
}

impl Logs {
    pub fn new() -> Self {
        let sender = broadcast::Sender::<LogMessage>::new(100);

        Self {
            history: Default::default(),
            live: sender.subscribe(),
            sender: Some(sender),
        }
    }

    pub fn close(&mut self, stop_reason: StopReason) {
        let Some(sender) = self.sender.take() else {
            warn!("already closed");
            return;
        };

        let history = self.history.clone();
        task::spawn(async move {
            let message = format!("Stopping logs because of ({:?}).", stop_reason);
            let log_message = LogMessage {
                component_origin: LogComponentOrigin::EdgeServer,
                level: LogLevel::Info,
                message,
            };

            let mut history_lock = history.write().await;
            let _ = sender.send(log_message.clone());
            history_lock.push(log_message);
        });
    }

    pub async fn push(&self, log_message: LogMessage) {
        let Some(sender) = self.sender.as_ref() else {
            warn!(
                "Tried to send log ({}) but already closed",
                log_message.message
            );
            return;
        };

        let mut history_lock = self.history.write().await;
        let _ = sender.send(log_message.clone());
        history_lock.push(log_message);
    }

    pub async fn stream_with_history(
        &self,
    ) -> impl Stream<Item = Result<LogMessage, BroadcastStreamRecvError>> + Send + Sync + 'static
    {
        let live_rx;
        let history;
        {
            let history_guard = self.history.read().await;
            live_rx = self.live.resubscribe();
            history = history_guard.clone();
        }

        let history_stream = stream::iter(history.into_iter().map(Ok));
        let live_stream = BroadcastStream::new(live_rx);

        history_stream.chain(live_stream)
    }
}
