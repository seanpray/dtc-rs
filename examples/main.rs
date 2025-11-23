use dtc_rs::DTC::{self, CURRENT_VERSION, GENERAL_IDENTIFIER_LENGTH, HEARTBEAT, LOGON_REQUEST, TRADE_ACCOUNT_LENGTH, USERNAME_PASSWORD_LENGTH};
use std::io::prelude::*;
use std::net::TcpStream;
use zerocopy::{TryFromBytes, IntoBytes};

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

    let mut authenticated = false;
    loop {
        let payload_size = stream.read_to_end(&mut buf).unwrap();
        println!("msg");
        if payload_size == 0 {
            println!("Recieved Empty Payload, Closing");
            break;
        }
        let bytes = &buf[..payload_size];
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
                    }
                }
                // ... other message types
                _ => {}
            }
        }
    }
}
