use std::time::{Duration, Instant};

use crate::devices::prelude::*;

const UART_CLK: u64 = 24_000_000;

mod lcr {
    pub const DLAB: usize = 7;
}

mod lsr {
    pub const THRE: usize = 5;
    pub const TEMT: usize = 6;
}

/// PP5020 serial controller
#[derive(Debug)]
pub struct Serial {
    label: &'static str,

    ier: u8,
    fcr: u8,
    lcr: u8,
    mcr: u8,
    asr: u8,
    dll: u8,
    dlm: u8,

    tx_busy_until: Option<Instant>,
}

impl Serial {
    pub fn new(label: &'static str) -> Serial {
        Serial {
            label,

            ier: 0,
            fcr: 0,
            lcr: 0,
            mcr: 0,
            asr: 0,
            dll: 0,
            dlm: 0,

            tx_busy_until: None,
        }
    }

    fn dlab(&self) -> bool {
        self.lcr.get_bit(lcr::DLAB)
    }

    fn byte_time(&self) -> Option<Duration> {
        let divisor = (self.dlm as u64) << 8 | self.dll as u64;
        if divisor == 0 {
            return None;
        }
        Some(Duration::from_nanos(10 * 16 * divisor * 1_000_000_000 / UART_CLK))
    }

    fn transmit(&mut self, val: u8) {
        if let Some(byte_time) = self.byte_time() {
            let now = Instant::now();
            let start = match self.tx_busy_until {
                Some(t) if t > now => t,
                _ => now,
            };
            self.tx_busy_until = Some(start + byte_time);
        }

        match val {
            0x20..=0x7e | b'\n' | b'\r' | b'\t' => print!("{}", val as char),
            _ => trace!(target: "SERIAL", "[{}] tx {:#04x}", self.label, val),
        }
    }

    fn lsr(&self) -> u8 {
        let (thre, temt) = match (self.tx_busy_until, self.byte_time()) {
            (Some(busy_until), Some(byte_time)) => {
                let now = Instant::now();
                (now + byte_time >= busy_until, now >= busy_until)
            }
            _ => (true, true),
        };
        let mut val: u8 = 0;
        val.set_bit(lsr::THRE, thre).set_bit(lsr::TEMT, temt);
        val
    }
}

impl Device for Serial {
    fn kind(&self) -> &'static str {
        "Serial"
    }

    fn label(&self) -> Option<&'static str> {
        Some(self.label)
    }

    fn probe(&self, offset: u32) -> Probe {
        let reg = match offset {
            0x00 => "RBR/THR/DLL",
            0x04 => "IER/DLM",
            0x08 => "FCR/IIR",
            0x0c => "LCR",
            0x10 => "MCR",
            0x14 => "LSR",
            0x18 => "MSR", // Modem Status Register
            0x1c => "SPR", // Scratch Pad Register
            0x20 => "IRDA", // IrDA Pulse Coding Register
            0x3c => "ASR", // Autobaud Sense Register
            _ => return Probe::Unmapped,
        };

        Probe::Register(reg)
    }
}

impl Memory for Serial {
    fn r32(&mut self, offset: u32) -> MemResult<u32> {
        match offset {
            0x00 if self.dlab() => Ok(self.dll as u32),
            0x00 => {
                // TODO: properly wire up uart
                Err(StubRead(Info, 0))
            }
            0x04 if self.dlab() => Ok(self.dlm as u32),
            0x04 => Ok(self.ier as u32),
            0x08 => Ok(self.fcr as u32),
            0x0c => Ok(self.lcr as u32),
            0x10 => Ok(self.mcr as u32),
            0x14 => Ok(self.lsr() as u32),
            0x18..=0x30 => Err(StubRead(Warn, 0)), // 3g diag
            0x3c => Ok(self.asr as u32),
            _ => Err(Unexpected),
        }
    }

    fn w32(&mut self, offset: u32, val: u32) -> MemResult<()> {
        let val = val.trunc_to_u8()?;

        match offset {
            0x00 if self.dlab() => Ok(self.dll = val),
            0x00 => Ok(self.transmit(val)),
            0x04 if self.dlab() => Ok(self.dlm = val),
            0x04 => Ok(self.ier = val),
            0x08 => Ok(self.fcr = val),
            0x0c => Ok(self.lcr = val),
            0x10 => Ok(self.mcr = val),
            0x14 => Err(InvalidAccess),
            0x18..=0x30 => Err(StubWrite(Warn, ())), // 3g diag
            0x3c => Ok(self.asr = val),
            _ => Err(Unexpected),
        }
    }
}
