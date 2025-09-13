use std::ops::Mul;

use postgres::{Client, Error, NoTls};

use crate::device::{DeviceData, DeviceSensorsInfo};

pub fn sync_device_sensors_info(device_sensors_info: &DeviceSensorsInfo) -> Result<String, Error> {
    let mut client = Client::connect("postgresql://data_beacon_user:data_beacon_user@192.168.1.200/data_beacon", NoTls)?;
    let device_already_exists = !client.query("SELECT 1 FROM devices WHERE device_id = $1", &[&device_sensors_info.device_id()])?.is_empty();

    match device_already_exists {
        true => {client.execute(
            "UPDATE devices SET sensors = $1 WHERE device_id = $2",
            &[&device_sensors_info.sensors_to_string(), &device_sensors_info.device_id()],
        )?;}

        false => {client.execute(
            "INSERT INTO devices (device_id, sensors) VALUES ($1, $2)",
            &[&device_sensors_info.device_id(), &device_sensors_info.sensors_to_string()],
        )?;}
    }

    client.close()?;
    
    Ok(String::from("Salvo com sucesso"))
}

pub fn store_telemetry_log(device_telemetry: &DeviceData) ->Result<String, Error> {
    let mut client = Client::connect("postgresql://data_beacon_user:data_beacon_user@192.168.1.200/data_beacon", NoTls)?;

    for data in device_telemetry.telemetry() {
        let converted_sensor_value: i32 = {
            let a = data.value().mul(1000.0);
            a as i32
        };

        client.execute(
            "INSERT INTO telemetry (device_id, sensor_name, sensor_value) VALUES ($1, $2, $3)",
            &[&device_telemetry.device_id(), &data.data_type(), &converted_sensor_value],
        )?;
    }

    client.close()?;

    Ok(String::from("Salvo com sucesso."))
}