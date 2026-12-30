use embassy_executor::Spawner;
use esp_hal::gpio::{Input, InputConfig};

use personal_hopspot_core as screen;
use personal_rns::interfaces::InterfaceId;

use crate::s3::{
    self, BoardFace, Esp32S3Board, HeadlessBoardDisplay, NoGnss, S3BoardHardware,
    S3InterfaceHardware, S3ManifoldHardware, S3UsbHardware,
};

const USB_INTERFACE_ID: InterfaceId = InterfaceId::new(*b"xiaos3pl");

/// `msgpack([display_name, stamp_cost])` for the built-in `lxmf.delivery` destination.
const ANNOUNCE_APP_DATA: &[u8] = b"\x92\xc4\x1dPersonal Hopspot XIAO S3 Plus\xc0";
const NODE_ANNOUNCE_APP_DATA: &[u8] = b"Personal Hopspot XIAO S3 Plus";

/// Seeed Studio XIAO ESP32S3 Plus. No expansion pin is claimed, so a stacked carrier or radio
/// board is left undriven.
pub struct XiaoEsp32S3PlusBoard;

impl Esp32S3Board for XiaoEsp32S3PlusBoard {
    const ANNOUNCE_APP_DATA: &'static [u8] = ANNOUNCE_APP_DATA;
    const NODE_ANNOUNCE_APP_DATA: &'static [u8] = NODE_ANNOUNCE_APP_DATA;
    const BOOT_BANNER: &'static str = "HOPSPOT_XIAO_ESP32S3_PLUS";
    const USB_INTERFACE_ID: InterfaceId = USB_INTERFACE_ID;
    const MEMORY_PROFILE: &'static personal_hopspot_memory::MemoryProfile =
        &personal_hopspot_memory::XIAO_ESP32S3_PLUS;
    type Display = HeadlessBoardDisplay;
    // GPIO10 is labelled ADC_BAT, but the board ships without the divider that would connect it.
    type Battery = screen::NoBattery;
    type Gnss = NoGnss;

    async fn bringup(
        mut p: esp_hal::peripherals::Peripherals,
    ) -> S3BoardHardware<Self::Display, Self::Battery, Self::Gnss> {
        // XIAO ESP32S3 Plus uses the ESP32-S3R8 SiP: 8 MiB Octal PSRAM and 16 MiB flash.
        let (sw_int1, timebase, rtc) = s3::boot_common!(
            p,
            Self::BOOT_BANNER,
            ::esp_hal::psram::PsramConfig {
                mode: ::esp_hal::psram::PsramMode::OctalSpi,
                size: ::esp_hal::psram::PsramSize::Size(8 * 1024 * 1024),
                ram_frequency: ::esp_hal::psram::SpiRamFreq::Freq40m,
                ..::core::default::Default::default()
            }
        );
        let runtime_bootstrap =
            s3::bootstrap_s3_runtime(&mut p.RNG, &mut p.ADC1, Self::MEMORY_PROFILE).await;

        log::info!("headless board: display, battery gauge, and GNSS unavailable");

        S3BoardHardware {
            runtime_bootstrap,
            face: BoardFace {
                display: HeadlessBoardDisplay,
                battery: screen::NoBattery,
                button: Input::new(
                    p.GPIO0,
                    InputConfig::default().with_pull(esp_hal::gpio::Pull::Up),
                ),
            },
            gnss: NoGnss,
            interface_hardware: S3InterfaceHardware {
                usb: S3UsbHardware::SerialJtag(p.USB_DEVICE),
                wifi: p.WIFI,
                bluetooth: p.BT,
            },
            manifold: S3ManifoldHardware {
                cpu_control: p.CPU_CTRL,
                software_interrupt: sw_int1,
                timebase,
                rtc,
            },
        }
    }
}

pub async fn run(spawner: Spawner) {
    s3::run::<XiaoEsp32S3PlusBoard>(spawner).await
}
