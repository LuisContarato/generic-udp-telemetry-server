mod sensor;

use serde::{Deserialize, Serialize};
use sensor::SensorData;

#[derive(Serialize, Deserialize, Debug)]
pub struct DeviceData {
    device_id: String,
    timestamp: i32,
    telemetry: Vec<SensorData>,
}

impl DeviceData {
    pub fn from_json_str(json_string: &str) -> DeviceData {
        match serde_json::from_str(json_string) {
            Ok(result) => result,
            Err(error) => panic!("Problem deserializing the data: {error:?}"),
        }
    }

    pub fn telemetry(&self) -> std::slice::Iter<'_, SensorData> {
        self.telemetry.iter()
    }

    pub fn device_id(&self) -> String {
        self.device_id.clone()
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DeviceSensorsInfo {
    device_id: String,
    timestamp: i32,
    sensors: Vec<String>,
}

impl DeviceSensorsInfo {
    pub fn from_json_str(json_string: &str) -> DeviceSensorsInfo {
        match serde_json::from_str(json_string) {
            Ok(result) => result,
            Err(error) => panic!("Erro deserializing data from sensors info. {}", error)
        }
    }

    pub fn sensors_to_string(&self) -> String {
        self.sensors.join(",")
    }

    pub fn device_id(&self) -> String {
        self.device_id.clone()
    }
}