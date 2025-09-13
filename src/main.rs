use std::{env, io::Write, net::{Ipv4Addr, Shutdown, TcpStream, UdpSocket}, time::Duration};
use std::thread;
use temperature_socket_server::{database::{store_telemetry_log, sync_device_sensors_info}, device::DeviceData};
use temperature_socket_server::device::DeviceSensorsInfo;

fn main() -> std::io::Result<()> {
    env::set_var("RUST_BACKTRACE", "1");

    thread::spawn(move || {
        welcome_new_devices();
    });

    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 60001)).unwrap();
    let mut buf = [0; 512];
    loop {
        let (number_of_bytes, src_addr) = socket.recv_from(&mut buf).expect("Didn't receive data");
        let filled_buf = &mut buf[..number_of_bytes];
        println!("{}", String::from_utf8_lossy(filled_buf));
        println!("{}", src_addr.ip());
        println!("{}", number_of_bytes);

        let string_received = String::from_utf8_lossy(filled_buf);
        
        let deserialized = DeviceData::from_json_str(string_received.to_string().as_str());
        
        match store_telemetry_log(&deserialized) {
            Ok(_) => {
                println!("Conexão estabelecida com banco de dados.");
            },
            Err(erro) => {
                println!("Problema ao se conectar ao banco de dados. Dados recebidos foram perdidos. Erro {}.", erro);
            },
        }
    }
}

fn welcome_new_devices() {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 60002)).unwrap();
    let mut buf = [0; 512];
    loop {
        let (number_of_bytes, src_addr) = socket.recv_from(&mut buf).expect("Didn't receive data");
        let filled_buf = &mut buf[..number_of_bytes];
        println!("{}", String::from_utf8_lossy(filled_buf));
        println!("{}", src_addr.ip());
        println!("{}", number_of_bytes);

        let string_received = String::from_utf8_lossy(filled_buf);
        
        let deserialized = DeviceSensorsInfo::from_json_str(&string_received);

        thread::sleep(Duration::from_secs(2));

        match sync_device_sensors_info(&deserialized) {
            Ok(success_message) => {
                println!("{}", success_message);
            },
            Err(error) => {
                println!("{}", error);
            },
        };

        let mut stream = match TcpStream::connect(format!("{}{}", String::from(src_addr.ip().to_string()), ":60002")) {
            Ok(stream) => {
                println!("Conexão TCP estabelecida"); 
                stream
            },
            Err(erro) => {
                println!("Não foi possível conectar ao IP do novo dispositivo. Erro: {}", erro); 
                continue
            },
        };

        match stream.write(format!("{}{}{}", "Device ", deserialized.device_id(), " registered").as_bytes()) {
            Ok(_) => {println!("Dispositivo registrado com sucesso.")},
            Err(erro) => {println!("Erro ao tentar se comunicar com o novo dispositivo. Erro: {}", erro)},
        };

        match stream.shutdown(Shutdown::Write) {
            Ok(_) => {
                println!("TCPStream closed");
            },
            Err(erro) => {println!("Problem closing TCPStream. Erro: {}", erro)},
        };
    }
}