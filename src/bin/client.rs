use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    thread,
};

fn main() -> io::Result<()> {
    let stream = TcpStream::connect("127.0.0.1:7878")?;

    // Clone the connection for receiving.
    let receive_stream = stream.try_clone()?;

    // Receiving thread
    thread::spawn(move || {
        let mut reader = BufReader::new(receive_stream);
        let mut message = String::new();

        loop {
            message.clear();

            match reader.read_line(&mut message) {
                Ok(0) => {
                    println!("Server disconnected");
                    break;
                }
                Ok(_) => {
                    // terminal message UI correction regex
                    print!("\r\x1B[2K");
                    print!("\n{message}");
                    print!("message: ");
                    io::stdout().flush().unwrap();
                }
                Err(error) => {
                    eprintln!("Receive error: {error}");
                    break;
                }
            }
        }
    });

    // Main thread handles sending
    let mut writer = stream;
    let stdin = io::stdin();
    
    let mut input  = stdin.lock();

    loop {
        let mut message = String::new();

        print!("message: ");
        io::stdout().flush()?;

        if input.read_line(&mut message)? == 0{
            break;
        }

        if message.trim() == "exit" {
            break;
        }

        writer.write_all(message.as_bytes())?;
    }

    Ok(())
}