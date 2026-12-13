use std::io;
use std::net::{IpAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub mod error;
pub mod info;

use anyhow::{Context, bail};
use async_io::Async;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use futures::executor::{LocalPool, LocalSpawner};
use futures::task::LocalSpawnExt;
use futures::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, FutureExt, StreamExt, try_join};
use log::{error, info};
use the_beginner_car_tcp_protocol::{
    TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};

type IncomingCallback = Arc<dyn Fn(&TheBeginnerCarIncomingMessages) + Send + Sync>;
type ListenerList = Arc<Mutex<Vec<IncomingCallback>>>;
type OutgoingSubscriberList = Arc<Mutex<Vec<UnboundedSender<TheBeginnerCarOutgoingMessages>>>>;

pub const EDGE_IP: &str = "192.168.0.103";

#[derive(Clone)]
pub struct TcpServer {
    outgoing_subscribers: OutgoingSubscriberList,
    listeners: ListenerList,
    thread_handle: Arc<JoinHandle<()>>,
}

impl std::fmt::Debug for TcpServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TcpServer")
            .field(
                "outgoing_subscribers_count",
                &self.outgoing_subscribers.lock().unwrap().len(),
            )
            .field("listeners_count", &self.listeners.lock().unwrap().len())
            .field("thread_handle", &self.thread_handle)
            .finish()
    }
}

impl TcpServer {
    pub fn new() -> Self {
        let outgoing_subscribers: OutgoingSubscriberList = Arc::new(Mutex::new(Vec::new()));
        let listeners: ListenerList = Arc::new(Mutex::new(Vec::new()));

        let thread_handle = std::thread::Builder::new()
            .name("tcp_handle".to_string())
            .stack_size(8 * 1024)
            .spawn({
                let outgoing_subscribers = outgoing_subscribers.clone();
                let listeners = listeners.clone();
                move || {
                    let mut local_executor = LocalPool::new();
                    let spawner = local_executor.spawner();
                    local_executor
                        .spawner()
                        .spawn_local(
                            async move {
                                accept(spawner, outgoing_subscribers, listeners)
                                    .await
                                    .unwrap();

                                Result::<_, anyhow::Error>::Ok(())
                            }
                            .map(Result::unwrap),
                        )
                        .unwrap();

                    local_executor.run();
                }
            })
            .unwrap();

        Self {
            outgoing_subscribers,
            listeners,
            thread_handle: Arc::new(thread_handle),
        }
    }

    /// Sends an outgoing message to all currently connected TCP clients.
    pub fn send(&self, message: TheBeginnerCarOutgoingMessages) {
        self.outgoing_subscribers
            .lock()
            .unwrap()
            .retain(|tx| tx.unbounded_send(message.clone()).is_ok());
    }

    /// Registers a callback that will be invoked for every incoming message.
    pub fn on_message<F>(&self, callback: F)
    where
        F: Fn(&TheBeginnerCarIncomingMessages) + Send + Sync + 'static,
    {
        self.listeners.lock().unwrap().push(Arc::new(callback));
    }
}

impl Default for TcpServer {
    fn default() -> Self {
        Self::new()
    }
}

async fn handle(
    stream: Async<TcpStream>,
    outgoing_messages_receiver: UnboundedReceiver<TheBeginnerCarOutgoingMessages>,
    listeners: ListenerList,
) {
    let (reader, writer) = stream.split();

    if let Err(err) = try_join!(
        handle_incoming(reader, listeners),
        handle_outgoing(writer, outgoing_messages_receiver),
    ) {
        error!("TCP connection ended: {err:#}");
    }
}

async fn handle_incoming<R>(mut reader: R, listeners: ListenerList) -> anyhow::Result<()>
where
    R: AsyncRead + Unpin,
{
    let mut bytes = Vec::with_capacity(1024);

    loop {
        let mut len_bytes = [0u8; 4];
        reader
            .read_exact(&mut len_bytes)
            .await
            .context("reading incoming frame length")?;

        let len = u32::from_be_bytes(len_bytes) as usize;

        if len > 32 * 1024 {
            bail!("Incoming message too large: {len} bytes");
        }

        bytes.resize(len, 0);
        reader
            .read_exact(&mut bytes)
            .await
            .context("reading incoming frame payload")?;

        let message: TheBeginnerCarIncomingMessages =
            postcard::from_bytes(&bytes).context("decoding incoming message")?;

        // Reclaim large transient buffers (e.g., incoming WASM binary) before
        // invoking callbacks so downstream SPI serialization has full contiguous heap.
        if bytes.capacity() > 2048 {
            bytes = Vec::with_capacity(1024);
        }

        let callbacks: Vec<IncomingCallback> = listeners.lock().unwrap().clone();
        for callback in callbacks {
            callback(&message);
        }
    }
}

async fn handle_outgoing<W>(
    mut writer: W,
    mut outgoing_messages_receiver: UnboundedReceiver<TheBeginnerCarOutgoingMessages>,
) -> anyhow::Result<()>
where
    W: AsyncWrite + Unpin,
{
    let mut buf = vec![0u8; 2048];

    while let Some(message) = outgoing_messages_receiver.next().await {
        let used =
            postcard::serialize_with_flavor(&message, postcard::ser_flavors::Slice::new(&mut buf))
                .context("encoding outgoing message")?;

        let len = u32::try_from(used.len()).context("outgoing message exceeds u32 frame length")?;

        writer
            .write_all(&len.to_be_bytes())
            .await
            .context("writing outgoing frame length")?;

        writer
            .write_all(used)
            .await
            .context("writing outgoing frame payload")?;
    }

    anyhow::bail!("outgoing message channel closed")
}

pub async fn accept(
    spawner: LocalSpawner,
    outgoing_subscribers: OutgoingSubscriberList,
    listeners: ListenerList,
) -> Result<(), io::Error> {
    info!("Binding to port 8080");

    let addr = "0.0.0.0:8080".to_socket_addrs()?.next().unwrap();
    let listener = Async::<TcpListener>::bind(addr)?;
    let Ok(edge_ip) = IpAddr::from_str(EDGE_IP) else {
        error!("EDGE_IP {EDGE_IP} is not valid");
        return Ok(());
    };

    loop {
        let stream = listener.accept().await;
        match stream {
            Ok((stream, addr)) => {
                if addr.ip() == edge_ip {
                    info!("Accepted the edge client ({addr})");
                } else {
                    info!("Accepted an unknown client ({addr})");
                }

                let (tx, rx) = mpsc::unbounded();
                outgoing_subscribers.lock().unwrap().push(tx);

                let listeners = listeners.clone();
                spawner.spawn_local(handle(stream, rx, listeners)).unwrap();
            }
            Err(e) => {
                error!("Error in tcp_server: {e}");
            }
        }
    }
}
