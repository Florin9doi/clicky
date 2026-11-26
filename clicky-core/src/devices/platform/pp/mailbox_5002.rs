use crate::devices::prelude::*;

#[derive(Debug)]
pub struct Mailbox5002 {
    irq: irq::Sender,
    status: u32,
    message: u32,
    config: u32,
}

impl Mailbox5002 {
    pub fn new(irq: irq::Sender) -> Mailbox5002 {
        Mailbox5002 {
            irq,
            status: 0,
            message: 0,
            config: 0,
        }
    }
}

impl Device for Mailbox5002 {
    fn kind(&self) -> &'static str {
        "Mailbox5002"
    }

    fn probe(&self, offset: u32) -> Probe {
        let reg = match offset {
            0x00 => "Status",
            0x04 => "Set",
            0x08 => "Clear",
            0x10 => "Message",
            0x20 => "(?) Config",
            _ => return Probe::Unmapped,
        };

        Probe::Register(reg)
    }
}

impl Memory for Mailbox5002 {
    fn r32(&mut self, offset: u32) -> MemResult<u32> {
        match offset {
            0x00 => Ok(self.status),
            0x10 => {
                self.irq.clear();
                Ok(self.message)
            }
            0x20 => Err(StubRead(Debug, self.config)),
            _ => Err(Unexpected),
        }
    }

    fn w32(&mut self, offset: u32, val: u32) -> MemResult<()> {
        match offset {
            0x04 => Ok(self.status |= val),
            0x08 => Ok(self.status &= !val),
            0x10 => {
                self.message = val;
                self.irq.assert();
                Ok(())
            }
            0x20 => Err(StubWrite(Debug, self.config = val)),
            _ => Err(Unexpected),
        }
    }
}
