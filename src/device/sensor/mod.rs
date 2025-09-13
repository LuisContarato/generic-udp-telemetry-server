use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct SensorData {
    data_type: String,
    value: f32
}

impl SensorData {
    pub fn new_sensor_data (data_type: String, value: f32) -> SensorData
    {
        SensorData {
            data_type, value
        }
    }

    pub fn data_type(&self) -> String {
        self.data_type.clone()
    }

    pub fn value(&self) -> f32 {
        self.value
    }
}