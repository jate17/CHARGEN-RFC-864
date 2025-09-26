use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::net::Shutdown;

fn handle(mut stream: TcpStream)  -> std::io::Result<()> {
    let mut buffer = [0u8; 512];
    loop {
        stream.write_all(b"! \" # ... ~");
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:19")?;

    for stream in listener.incoming() {

        let mut stream = stream?;
        let peer = stream.peer_addr()?;
        println!("[NEWCON] {:?}", peer);

        handle(stream);
    }

    Ok(())
}


