use dtc_rs::DTC::{
    self, CURRENT_VERSION, GENERAL_IDENTIFIER_LENGTH, LOGON_REQUEST,
    TRADE_ACCOUNT_LENGTH, USERNAME_PASSWORD_LENGTH,
};
use std::io::{prelude::*, BufReader};
use std::net::TcpStream;
use zerocopy::{IntoBytes, TryFromBytes};

fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:11099").unwrap();

    println!("Connected to DTC server!");

    let mut buf = Vec::with_capacity(1024);

    let mut login_request = DTC::LogonRequest {
        Size: 0,
        type_: LOGON_REQUEST,
        ProtocolVersion: CURRENT_VERSION,
        Username: [0; USERNAME_PASSWORD_LENGTH],
        Password: [0; USERNAME_PASSWORD_LENGTH],
        GeneralTextData: [0; GENERAL_IDENTIFIER_LENGTH],
        Integer_1: 0,
        Integer_2: 0,
        HeartbeatIntervalInSeconds: 5,
        Unused1: 0,
        TradeAccount: [0; TRADE_ACCOUNT_LENGTH],
        HardwareIdentifier: [0; GENERAL_IDENTIFIER_LENGTH],
        ClientName: [0; 32],
        MarketDataTransmissionInterval: 1000,
    };
    login_request.Size = std::mem::size_of::<DTC::LogonRequest>() as u16;

    stream.write_all(login_request.as_bytes()).unwrap();

    let mut reader = BufReader::new(stream);

    let mut authenticated = false;
    loop {
        let mut header_buf = [0u8; 4]; // Assuming 4-byte header
        reader.read_exact(&mut header_buf).unwrap();

        // Parse header to get message size
        let header = DTC::MessageHeader::try_ref_from_bytes(&header_buf).unwrap();
        let total_message_size = header.Size as usize; // or whatever field has the size

        // Read the rest of the message
        let mut message_buf = vec![0u8; total_message_size - 4]; // minus header size
        reader.read_exact(&mut message_buf).unwrap();

        // Combine header and message
        buf.clear();
        buf.extend_from_slice(&header_buf);
        buf.extend_from_slice(&message_buf);

        println!("Received message of size: {}", buf.len());

        // Process the message
        let bytes = &buf[..];
        if bytes.len() < std::mem::size_of::<DTC::MessageHeader>() {
            println!("Message too short for a header");
            return;
        }
        let msg = DTC::MessageHeader::try_ref_from_bytes(&bytes[..4]);
        if let Ok(header) = msg {
            println!("Header Type: {}", header.type_);
            match header.type_ {
                DTC::MARKET_DEPTH_SNAPSHOT_LEVEL_FLOAT => {
                    if let Ok(msg) = DTC::MarketDepthSnapshotLevelFloat::try_ref_from_bytes(bytes) {
                        // Now you can safely use msg
                        println!("Got market depth: {:?}", msg);
                    }
                }
                DTC::LOGON_RESPONSE => {
                    if let Ok(msg) = DTC::LogonResponse::try_ref_from_bytes(bytes) {
                        // Now you can safely use msg
                        println!("logon response: {:?}", msg);
                        authenticated = true;
                    }
                }
                DTC::HEARTBEAT => {
                    if let Ok(msg) = DTC::Heartbeat::try_ref_from_bytes(bytes) {
                        println!("Heartbeat: {:?}", msg);
                    }
                }
                // ... other message types
                _ => {}
            }
        }
    }
}
