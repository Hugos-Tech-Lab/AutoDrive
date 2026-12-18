use embassy_time::with_timeout;
use esp_idf_svc::{
    hal::{
        gpio::{Input, InputPin, Output, OutputPin, PinDriver, Pull},
        spi::SPI2,
    },
    sys::*,
};
use futures::executor::block_on;
use serde::{Deserialize, Serialize};
use std::{cell::Cell, ffi::c_void, marker::PhantomData, ptr, thread, time::Duration};

use crate::spi_packet::{PACKET_SIZE, SpiPacket, SpiPackets};

const INITIAL_BUF_CAPACITY: usize = 1024;
const MAX_RETAINED_CAPACITY: usize = 4096;

pub trait RequestFamily {
    type Request<'de>: Deserialize<'de>;
}

pub struct BufferStealer<'a> {
    buf: &'a [u8],
    steal_range: &'a Cell<Option<(usize, usize)>>,
}

impl<'a> BufferStealer<'a> {
    /// Schedules `subslice` (which must point inside the incoming `request_buf`)
    /// to be extracted in-place into an owned `Vec<u8>` with zero heap copies
    /// as soon as the borrowed request is dropped.
    pub fn steal_subslice(&self, subslice: &'a [u8]) {
        let base = self.buf.as_ptr() as usize;
        let ptr = subslice.as_ptr() as usize;
        let len = subslice.len();
        assert!(ptr >= base && ptr + len <= base + self.buf.len());

        let offset = ptr - base;
        self.steal_range.set(Some((offset, len)));
    }
}

pub struct SpiSlaveHardware<
    SCLK: InputPin + 'static,
    SDI: InputPin + 'static,
    SDO: OutputPin + 'static,
    SRDY: OutputPin + 'static,
    CS: InputPin + 'static,
    MRDY: InputPin + 'static,
> {
    pub spi_2: SPI2<'static>,
    pub a_sclk: SCLK,
    pub b_sdi: SDI,
    pub c_sdo: SDO,
    pub d_slave_ready_pin: SRDY,
    pub e_cs: CS,
    pub f_master_ready_pin: MRDY,
}

pub struct SpiSlave {
    host: spi_host_device_t,
    _not_send_sync: PhantomData<*mut ()>,
    slave_wants_data: PinDriver<'static, Output>,
    master_ready: PinDriver<'static, Input>,
}

impl SpiSlave {
    pub fn new<
        SCLK: InputPin + 'static,
        SDI: InputPin + 'static,
        SDO: OutputPin + 'static,
        SRDY: OutputPin + 'static,
        CS: InputPin + 'static,
        MRDY: InputPin + 'static,
    >(
        hardware: SpiSlaveHardware<SCLK, SDI, SDO, SRDY, CS, MRDY>,
    ) -> Result<Self, EspError> {
        let slave_wants_data = PinDriver::output(hardware.d_slave_ready_pin)?;
        let master_ready = PinDriver::input(hardware.f_master_ready_pin, Pull::Down)?;

        let bus_config = spi_bus_config_t {
            __bindgen_anon_1: spi_bus_config_t__bindgen_ty_1 {
                data0_io_num: hardware.b_sdi.pin() as _, // SDI (slave) - MOSI (master)
            },
            __bindgen_anon_2: spi_bus_config_t__bindgen_ty_2 {
                data1_io_num: hardware.c_sdo.pin() as _,
            },
            sclk_io_num: hardware.a_sclk.pin() as _,
            max_transfer_sz: 256,
            ..Default::default()
        };

        let slave_config = spi_slave_interface_config_t {
            spics_io_num: hardware.e_cs.pin() as _,
            queue_size: 1,
            mode: 0,
            flags: 0,
            post_setup_cb: None,
            post_trans_cb: None,
            ..Default::default()
        };

        // SPI_2 is deliberately unused by Rust but we need ownership of it because it's used here in unsafe code
        let _spi_2 = hardware.spi_2;
        let host = spi_host_device_t_SPI2_HOST;
        let err = unsafe {
            spi_slave_initialize(
                host,
                &bus_config,
                &slave_config,
                spi_common_dma_t_SPI_DMA_CH_AUTO,
            )
        };
        if let Some(err) = EspError::from(err) {
            return Err(err);
        }

        Ok(Self {
            host,
            _not_send_sync: PhantomData,
            slave_wants_data,
            master_ready,
        })
    }

    fn queue_trans(&self, transaction: &spi_slave_transaction_t) -> Result<(), EspError> {
        let err: esp_err_t = unsafe { spi_slave_queue_trans(self.host, transaction, u32::MAX) };
        if let Some(err) = EspError::from(err) {
            return Err(err);
        }

        Ok(())
    }

    fn trans_result(&self, transaction: &mut spi_slave_transaction_t) -> Result<usize, EspError> {
        let mut transaction_ptr: *mut spi_slave_transaction_t = transaction;

        let err: esp_err_t =
            unsafe { spi_slave_get_trans_result(self.host, &mut transaction_ptr, u32::MAX) };
        if let Some(err) = EspError::from(err) {
            return Err(err);
        }

        Ok((transaction.trans_len as usize).div_ceil(8))
    }

    pub fn wait_until_master_ready_pin(&mut self, is_high: bool) -> anyhow::Result<()> {
        let pin_number = self.master_ready.pin();

        let fut = async {
            if is_high {
                self.master_ready.wait_for_high().await
            } else {
                self.master_ready.wait_for_low().await
            }
        };

        match block_on(with_timeout(embassy_time::Duration::from_secs(1), fut)) {
            Ok(result) => {
                result.map_err(|err| anyhow::anyhow!("Failed to wait until ready pin: '{err:?}'"))
            }
            Err(_) => Err(anyhow::anyhow!(
                "Timeout waiting for READY pin ({pin_number}) to be ({})",
                if is_high { "HIGH" } else { "LOW" }
            )),
        }?;

        Ok(())
    }

    pub fn wait_until_master_has_no_transaction(&mut self) -> anyhow::Result<()> {
        self.wait_until_master_ready_pin(false)
    }

    fn read(&mut self, rx: &mut [u8; PACKET_SIZE], tx: &[u8; PACKET_SIZE]) -> anyhow::Result<()> {
        let mut transaction = spi_slave_transaction_t {
            length: tx.len() * 8,
            trans_len: 0,
            rx_buffer: rx.as_mut_ptr() as *mut c_void,
            tx_buffer: tx.as_ptr() as *const c_void,
            user: ptr::null_mut(),
            flags: 0,
        };

        self.wait_until_master_has_no_transaction()?;
        self.queue_trans(&transaction)?;

        self.slave_wants_data.set_high()?;

        let _ = self.trans_result(&mut transaction)?;

        self.slave_wants_data.set_low()?;

        Ok(())
    }

    fn write(
        &mut self,
        data: &[u8; PACKET_SIZE],
        rx: &mut [u8; PACKET_SIZE],
    ) -> anyhow::Result<()> {
        let mut transaction = spi_slave_transaction_t {
            length: data.len() * 8,
            trans_len: 0,
            rx_buffer: rx.as_mut_ptr() as *mut c_void,
            tx_buffer: data.as_ptr() as *const c_void,
            user: ptr::null_mut(),
            flags: 0,
        };

        self.wait_until_master_has_no_transaction()?;
        self.queue_trans(&transaction)?;

        self.slave_wants_data.set_high()?;

        let _ = self.trans_result(&mut transaction)?;

        self.slave_wants_data.set_low()?;

        Ok(())
    }

    /// Listens for incoming SPI requests.
    ///
    /// Uses `RequestFamily` (GAT) so `Req::Request<'de>` can borrow `&'de [u8]` and `&'de str`
    /// directly from `request_buf` with zero heap copy.
    ///
    /// If the handler needs an owned `Vec<u8>` of a subslice, it calls `stealer.steal_subslice(slice)`
    /// and returns `Some(callback)`—transferring `request_buf` in-place once `request` is dropped.
    pub fn listen<Req, TRes, F, OnSteal>(&mut self, mut handler: F)
    where
        Req: RequestFamily,
        TRes: Serialize,
        F: for<'de> FnMut(Req::Request<'de>, BufferStealer<'de>) -> (TRes, Option<OnSteal>),
        OnSteal: FnOnce(Vec<u8>),
    {
        let mut connection_maybe_lost = false;
        let mut rx_frame = Box::new([0u8; PACKET_SIZE]);
        let zero_tx = Box::new([0u8; PACKET_SIZE]);
        let mut tx_frame = Box::new([0u8; PACKET_SIZE]);

        let mut request_buf: Vec<u8> = Vec::with_capacity(INITIAL_BUF_CAPACITY);
        let mut response_buf: Vec<u8> = Vec::with_capacity(INITIAL_BUF_CAPACITY);

        'requests: loop {
            if request_buf.capacity() > MAX_RETAINED_CAPACITY {
                request_buf = Vec::with_capacity(INITIAL_BUF_CAPACITY);
            } else {
                request_buf.clear();
            }

            let mut expected_packet_number: u8 = 0;

            loop {
                if let Err(e) = self.read(&mut rx_frame, &zero_tx) {
                    log::error!("Cannot read packet: {}", e);
                    connection_maybe_lost = true;
                    continue 'requests;
                }
                let packet = match SpiPacket::from_bytes(rx_frame.as_ref()) {
                    Ok(packet) => packet,
                    Err(e) => {
                        log::error!(
                            "Cannot decode packet (hdr={:?}): '{:?}'. Is the SPI bridge OKAY?",
                            &rx_frame[..4],
                            e
                        );
                        thread::sleep(Duration::from_millis(1));
                        connection_maybe_lost = true;
                        continue 'requests;
                    }
                };

                // Resync guard: if we rebooted or dropped a frame, discard until packet 0 arrives.
                if packet.packet_number != expected_packet_number {
                    log::warn!(
                        "Out-of-order SPI packet: got {}, expected {} (total {}). Resyncing...",
                        packet.packet_number,
                        expected_packet_number,
                        packet.total_packets
                    );
                    connection_maybe_lost = true;
                    continue 'requests;
                }

                expected_packet_number += 1;
                request_buf.extend_from_slice(packet.payload());

                if packet.is_last() {
                    break;
                }
            }

            if connection_maybe_lost {
                log::info!("Success. Recovered after a potential lost connection.");
                connection_maybe_lost = false;
            }

            let steal_range = Cell::new(None);
            let (response, on_steal) = {
                let request: Req::Request<'_> = match postcard::from_bytes(&request_buf) {
                    Ok(packet) => packet,
                    Err(e) => {
                        log::error!("Cannot get request from bytes: {:?}", e);
                        continue 'requests;
                    }
                };

                let stealer = BufferStealer {
                    buf: &request_buf,
                    steal_range: &steal_range,
                };

                handler(request, stealer)
            };

            if let (Some((offset, len)), Some(callback)) = (steal_range.get(), on_steal) {
                let mut owned_buf =
                    std::mem::replace(&mut request_buf, Vec::with_capacity(INITIAL_BUF_CAPACITY));
                owned_buf.copy_within(offset..offset + len, 0);
                owned_buf.truncate(len);
                callback(owned_buf);
            } else if request_buf.capacity() > MAX_RETAINED_CAPACITY {
                request_buf = Vec::with_capacity(INITIAL_BUF_CAPACITY);
            }

            response_buf.clear();
            response_buf = match postcard::to_extend(&response, core::mem::take(&mut response_buf))
            {
                Ok(bytes) => bytes,
                Err(e) => {
                    log::error!("Cannot serialize response: {:?}", e);
                    response_buf = Vec::with_capacity(INITIAL_BUF_CAPACITY);
                    continue 'requests;
                }
            };

            {
                let packets = match SpiPackets::from_payload(&response_buf) {
                    Ok(packets) => packets,
                    Err(e) => {
                        log::error!("Cannot recreate packets: {:?}", e);
                        continue 'requests;
                    }
                };

                for packet in packets.iter() {
                    *tx_frame = packet.to_bytes();
                    if let Err(err) = self.write(&tx_frame, &mut rx_frame) {
                        log::error!("Cannot write packet: {:?}", err);
                        continue 'requests;
                    }
                }
            }

            if response_buf.capacity() > MAX_RETAINED_CAPACITY {
                response_buf = Vec::with_capacity(INITIAL_BUF_CAPACITY);
            }
        }
    }
}

impl Drop for SpiSlave {
    fn drop(&mut self) {
        unsafe {
            spi_slave_free(self.host);
        }
    }
}
