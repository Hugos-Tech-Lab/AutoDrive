use anyhow::bail;
use esp_idf_hal::sys;
use hardware_config::config::HARDWARE_CONFIG_FILE;
use hardware_config::{TheBeginnerCarMetadataConfig, config::HARDWARE_CONFIG};

pub fn verify_device_is_registered() -> anyhow::Result<TheBeginnerCarMetadataConfig> {
    let mut mac = [0u8; 6];

    unsafe {
        sys::esp_read_mac(mac.as_mut_ptr(), sys::esp_mac_type_t_ESP_MAC_WIFI_STA);
    }

    let mac_address = mac
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join("-");

    let config = HARDWARE_CONFIG
        .the_beginner_cars
        .iter()
        .find(|the_beginner_car_metadata| {
            the_beginner_car_metadata.core_mcu_mac_address == &mac_address
        });

    let Some(the_beginner_car_metadata) = config else {
        bail!(
            "Device ({mac_address}) is not registered in {HARDWARE_CONFIG_FILE}: {:?}",
            HARDWARE_CONFIG.the_beginner_cars
        );
    };

    Ok(the_beginner_car_metadata.clone())
}
