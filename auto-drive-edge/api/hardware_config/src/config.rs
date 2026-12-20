use crate::{HardwareConfig, TheBeginnerCarMetadataConfig};

pub const HARDWARE_CONFIG: HardwareConfig = HardwareConfig {
    the_beginner_cars: &[
        TheBeginnerCarMetadataConfig {
            number_plate: "TBC 001",
            aruco_marker_id: 0,
            core_mcu_ip: "192.168.0.164",
            core_mcu_mac_address: "9C-CC-01-43-C7-74",
            runner_mcu_mac_address: "00-00-00-00-00-00",
        },
        // TheBeginnerCarMetadataConfig {
        //     number_plate: "TBC 002",
        //     aruco_marker_id: 1,
        //     core_mcu_ip: "192.168.0.197",
        //     core_mcu_mac_address: "9C-CC-01-43-E0-94",
        //     runner_mcu_mac_address: "00-00-00-00-00-00",
        // },
    ],
};

const fn const_str_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn is_valid_mac(mac: &str) -> bool {
    let bytes = mac.as_bytes();
    if bytes.len() != 17 {
        return false;
    }
    let mut i = 0;
    while i < 17 {
        if i % 3 == 2 {
            if bytes[i] != b'-' {
                return false;
            }
        } else if !bytes[i].is_ascii_hexdigit() {
            return false;
        }
        i += 1;
    }
    true
}

const fn is_valid_ipv4(ip: &str) -> bool {
    let bytes = ip.as_bytes();
    let mut i = 0;
    let mut octets = 0;
    let mut val: u16 = 0;
    let mut digits = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'.' {
            if digits == 0 || val > 255 {
                return false;
            }
            octets += 1;
            val = 0;
            digits = 0;
        } else if b.is_ascii_digit() {
            val = val * 10 + (b - b'0') as u16;
            digits += 1;
            if digits > 3 || val > 255 {
                return false;
            }
        } else {
            return false;
        }
        i += 1;
    }

    octets == 3 && digits > 0 && val <= 255
}

const _: () = {
    let cars = HARDWARE_CONFIG.the_beginner_cars;
    let placeholder_mac = "00-00-00-00-00-00";
    let mut i = 0;

    while i < cars.len() {
        // 1. Validate format of IP and both MAC addresses
        assert!(
            is_valid_ipv4(cars[i].core_mcu_ip),
            "Invalid core_mcu_ip format"
        );
        assert!(
            is_valid_mac(cars[i].core_mcu_mac_address),
            "Invalid core_mcu_mac_address format"
        );
        assert!(
            is_valid_mac(cars[i].runner_mcu_mac_address),
            "Invalid runner_mcu_mac_address format"
        );

        // 2. Ensure core and runner MAC on the same car aren't identical (unless unassigned placeholder)
        if !const_str_eq(cars[i].core_mcu_mac_address, placeholder_mac) {
            assert!(
                !const_str_eq(cars[i].core_mcu_mac_address, cars[i].runner_mcu_mac_address),
                "core_mcu_mac_address and runner_mcu_mac_address are identical on the same car"
            );
        }

        // 3. Compare against every subsequent car for duplicates
        let mut j = i + 1;
        while j < cars.len() {
            assert!(
                cars[i].aruco_marker_id != cars[j].aruco_marker_id,
                "Duplicate aruco_marker_id found"
            );
            assert!(
                !const_str_eq(cars[i].number_plate, cars[j].number_plate),
                "Duplicate number_plate found"
            );
            assert!(
                !const_str_eq(cars[i].core_mcu_ip, cars[j].core_mcu_ip),
                "Duplicate core_mcu_ip found"
            );

            // Check core vs core MAC
            assert!(
                !const_str_eq(cars[i].core_mcu_mac_address, cars[j].core_mcu_mac_address),
                "Duplicate core_mcu_mac_address found"
            );

            // Check runner vs runner MAC (ignoring "00-00-00-00-00-00" placeholders)
            if !const_str_eq(cars[i].runner_mcu_mac_address, placeholder_mac) {
                assert!(
                    !const_str_eq(
                        cars[i].runner_mcu_mac_address,
                        cars[j].runner_mcu_mac_address
                    ),
                    "Duplicate runner_mcu_mac_address found"
                );
            }

            assert!(
                !const_str_eq(cars[i].core_mcu_mac_address, cars[j].runner_mcu_mac_address)
                    && !const_str_eq(cars[i].runner_mcu_mac_address, cars[j].core_mcu_mac_address),
                "A core_mcu_mac_address matches another car's runner_mcu_mac_address"
            );

            j += 1;
        }

        i += 1;
    }
};
