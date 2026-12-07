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

// TODO scope by USER

impl UserStorage {
    pub fn new() -> Result<Self, ()> {
        let partition = EspNvsPartition::<NvsDefault>::take().unwrap();
        let nvs = EspNvs::new(partition, "user_storage", true).unwrap();
        Ok(Self {
            nvs,
            cached_values: Arc::new(Mutex::new(Vec::new())),
        })
    }

    // key must be of maximum 10 characters
    // user must be of maximum 5 characters
    pub fn get_i32(&self, key: u32, user: u32) -> Option<i32> {
        let mut cached_values = self.cached_values.lock().unwrap();
        let cached_value = cached_values
            .iter()
            .find(|cached_value| cached_value.user == user);

        let value;
        if let Some(cached_value) = cached_value {
            value = cached_value.value
        } else {
            value = self.nvs.get_i32(&format!("{}", key)).unwrap(); // TODO: convert number to hex
            cached_values.push(CachedValue {
                key,
                user,
                value,
                written: true,
            });
        }

        value
    }

    // key must be of maximum 10 characters
    pub fn set_i32(&self, key: u32, value: i32) {
        let mut cached_values = self.cached_values.lock().unwrap();
        let cached_value = cached_values
            .iter_mut()
            .find(|cached_value| cached_value.key == key);

        if let Some(cached_value) = cached_value {
            cached_value.value = Some(value);
            cached_value.written = false;
        } else {
            cached_values.push(CachedValue {
                key,
                user: 0,
                value: Some(value),
                written: false,
            });
        }

        self.save(); // TODO: only call save at the end of script
    }

    pub fn save(&self) {
        let mut cached_values = self.cached_values.lock().unwrap();

        for cached_value in cached_values
            .iter_mut()
            .filter(|cached_value| cached_value.written == false)
        {
            if let Some(value) = cached_value.value {
                self.nvs
                    .set_i32(&format!("{}", &cached_value.key), value)
                    .unwrap();
            }

            cached_value.written = true;
        }
    }
}
