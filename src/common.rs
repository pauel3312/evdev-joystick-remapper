use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(target_os = "linux")]
        {
        use evdev::FFEffectData;
    }
}

use hidapi::{HidApi, HidDevice};
use std::sync::Mutex;

pub struct HidEffectHandler {
    device: Mutex<Option<HidDevice>>,
    vendor_id: u16,
    product_id: u16,
}
impl HidEffectHandler {
    pub fn new(vendor_id: u16, product_id: u16) -> Self {

        let api = HidApi::new().unwrap();
        let device = api.open(vendor_id, product_id).unwrap();

        println!(
            "Found {}",
            device
                .get_device_info().unwrap()
                .product_string()
                .unwrap()
        );

        Self {
            device: Mutex::new(Some(device)),
            vendor_id,
            product_id,
        }
    }

    pub fn write_report(&self, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        let mut device = self
            .device
            .lock()
            .map_err(|e| format!("HID lock poisoned: {e}"))?;
        if let Some(current) = device.as_ref() {
            if current.write(bytes).is_ok() {
                return Ok(());
            }
            eprintln!("HID device disconnected; attempting to reconnect...");
            *device = None;
        }

        let api = HidApi::new()?;
        let reconnected = api.open(self.vendor_id, self.product_id)?;
        reconnected.write(bytes)?;
        *device = Some(reconnected);
        eprintln!("Reconnected to HID device");
        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub fn send_effect(
        &self,
        effect: &FFEffectData,
        value: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        match effect.kind {
            evdev::FFEffectKind::Rumble {
                strong_magnitude,
                weak_magnitude,
            } => {
                let bytes: [u8; 14];
                if value {
                    let strong_amount = strong_magnitude as f64 / u16::MAX as f64;
                    let weak_amount = weak_magnitude as f64 / u16::MAX as f64;
                    let total = ((3f64 * strong_amount + weak_amount) / 3f64).clamp(0.0, 1.0);
                    let val = (total * u8::MAX as f64) as u8;
                    // println!("weak: {}, strong: {}, out: {}", weak_magnitude, strong_magnitude, val);
                    bytes = gen_ursa_minor_vib_bytes(val);
                } else {
                    bytes = gen_ursa_minor_vib_bytes(0x00);
                }
                // for i in 0..14{
                //     print!("{:02X} ", bytes[i]);
                // }
                // println!();
                let _ = self.write_report(&bytes);
            }
            _ => {}
        }
        Ok(())
    }
}

pub fn gen_ursa_minor_vib_bytes(vib: u8) -> [u8; 14] {
    [
        0x02, 0x0a, 0xbf, 0x00, 0x00, 0x03, 0x49, 0x00, vib, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]
}

#[allow(dead_code)]
pub fn gen_ursa_minor_light_bytes(light: u8) -> [u8; 14] {
    [
        0x2, 0x20, 0xbb, 0x0, 0x0, 0x3, 0x49, 0x0, light, 0x0, 0x0, 0x0, 0x0, 0x0,
    ]
}
