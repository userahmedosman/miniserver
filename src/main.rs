use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;

    if bytes_read == 0 {
        return Ok(());
    }

    let received = String::from_utf8_lossy(&buffer[..bytes_read]);
    

    if received.trim() == "Hello Server" {
        println!("[TC]Server received: {received}");
        let reply = b"Hello Client\n";
       
        print!("Server replying: ");
        
        let data = String::from_utf8_lossy(&reply[..reply.len()]);
        print!("{data}");

        std::io::stdout().flush()?;
        stream.write_all(reply)?;
        stream.flush()?;
    } 
    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;
    let received = String::from_utf8_lossy(&buffer[..bytes_read]);
    
    if received.trim() == "How are you" {
        println!("\n[TC]Server received: {received}");
        let reply2 = b"I'm fine, how about you\n";
        
        print!("Server replying: ");
        let data = String::from_utf8_lossy(&reply2[..reply2.len()]);
        print!("{data}");

        std::io::stdout().flush()?;
        stream.write_all(reply2)?;
        stream.flush()?;
        
    }else{  
         println!("\n[UC]Server received: {received}");
         println!("replaying to [UC] unknown clients is frobbiden");
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                
               let handler =  thread::spawn(move||{
                    if let Err(err) = handle_client(stream) {
                    eprintln!("Client error: {err}");
                }
                });

                handler.join().unwrap();
            }
            Err(err) => {
                eprintln!("Connection failed: {err}");
            }
        }
    }

    Ok(())
}