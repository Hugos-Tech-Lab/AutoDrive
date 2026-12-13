use std::sync::{Arc, Mutex};

use esp_idf_svc::nvs::{EspNvs, EspNvsPartition, NvsDefault};

pub struct CachedValue {
    key: u32,
    user: u32,
    value: Option<i32>,
    written: bool,
}

pub struct UserStorage {
    nvs: EspNvs<NvsDefault>,
    cached_values: Arc<Mutex<Vec<CachedValue>>>,
}

impl UserStorage {
    pub fn new() -> Result<Self, ()> {
        let partition = EspNvsPartition::<NvsDefault>::take().unwrap();
        let nvs = EspNvs::new(partition, "user_storage", true).unwrap();
        Ok(Self {
            nvs,
            cached_values: Arc::new(Mutex::new(Vec::new())),
        })
    }

    // Formats user + key into a 13-char hex string (NVS max key length is 15 chars)
    fn make_nvs_key(user: u32, key: u32) -> String {
        format!("{:05x}{:08x}", user & 0xFFFFF, key)
    }

    pub fn get_current_user(&self) -> u32 {
        0
    }

    pub fn get_i32(&self, key: u32, user: u32) -> Option<i32> {
        let mut cached_values = self.cached_values.lock().unwrap();
        let cached_value = cached_values
            .iter()
            .find(|cv| cv.user == user && cv.key == key);

        if let Some(cached_value) = cached_value {
            cached_value.value
        } else {
            let nvs_key = Self::make_nvs_key(user, key);
            let value = self.nvs.get_i32(&nvs_key).unwrap();
            cached_values.push(CachedValue {
                key,
                user,
                value,
                written: true,
            });
            value
        }
    }

    pub fn set_i32(&self, key: u32, user: u32, value: i32) {
        {
            let mut cached_values = self.cached_values.lock().unwrap();
            let cached_value = cached_values
                .iter_mut()
                .find(|cv| cv.user == user && cv.key == key);

            if let Some(cached_value) = cached_value {
                cached_value.value = Some(value);
                cached_value.written = false;
            } else {
                cached_values.push(CachedValue {
                    key,
                    user,
                    value: Some(value),
                    written: false,
                });
            }
        }

        self.save(); // TODO: only call save at the end of script
    }

    pub fn save(&self) {
        let mut cached_values = self.cached_values.lock().unwrap();

        for cached_value in cached_values.iter_mut().filter(|cv| !cv.written) {
            if let Some(value) = cached_value.value {
                let nvs_key = Self::make_nvs_key(cached_value.user, cached_value.key);
                self.nvs.set_i32(&nvs_key, value).unwrap();
            }

            cached_value.written = true;
        }
    }
}
