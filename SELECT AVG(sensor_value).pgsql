SELECT AVG(sensor_value) 
FROM "telemetry" 
WHERE sensor_name = 'temperature' AND log_date BETWEEN '2024-12-29 00:00:00' AND '2024-12-29 23:59:59'
LIMIT 500;

select * from pg_stat_activity;

select * from telemetry order by id desc;

truncate telemetry;

select * from devices;

update devices set sensors = 'teste,teste' Where device_id = 'ESP32_001';