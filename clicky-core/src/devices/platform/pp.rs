//! Platform support for the PortalPlayer 50xx line of SoCs.

mod cachecon;
mod cfg_timer;
mod clcd;
mod cpucon;
mod cpuid;
mod devcon;
mod dma;
mod eide;
mod evp;
mod firewire;
mod flash;
mod gpio;
mod i2c;
mod i2s;
mod intcon;
mod mailbox;
mod mailbox_5002;
mod memcon;
mod mlcd;
mod opto;
mod ppcon;
mod rtc;
mod serial;
mod usb;
mod usec_timer;
mod pwm;
mod cpucon_5002;
mod cpucon_device;
mod devcon_5002;
mod devcon_device;
mod ppver_5002;
mod scroll;
mod tsb43aa82;
mod tv_out;
mod unk_5002_4000;
mod usb_5002;

pub use cachecon::*;
pub use cfg_timer::*;
pub use clcd::*;
pub use cpucon::*;
pub use cpuid::*;
pub use devcon::*;
pub use dma::*;
pub use eide::*;
pub use evp::*;
pub use firewire::*;
pub use flash::*;
pub use gpio::*;
pub use i2c::*;
pub use i2s::*;
pub use intcon::*;
pub use mailbox::*;
pub use mailbox_5002::*;
pub use memcon::*;
pub use mlcd::*;
pub use opto::*;
pub use ppcon::*;
pub use rtc::*;
pub use serial::*;
pub use usb::*;
pub use usec_timer::*;
pub use pwm::*;
pub use cpucon_5002::*;
pub use cpucon_device::*;
pub use devcon_5002::*;
pub use devcon_device::*;
pub use ppver_5002::*;
pub use scroll::*;
pub use tsb43aa82::*;
pub use tv_out::*;
pub use unk_5002_4000::*;
pub use usb_5002::*;

pub mod common {
    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    pub enum CpuId {
        Cpu,
        Cop,
    }

    impl std::fmt::Display for CpuId {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            match self {
                CpuId::Cpu => write!(f, "CPU"),
                CpuId::Cop => write!(f, "COP"),
            }
        }
    }
}
