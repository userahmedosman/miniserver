use std::io::{Write};
use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use miniserver::*;

enum Route{
    Home,
    Health,
    About,
    NotFound

}

fn request_route<'a>(method:&'a str, path:&'a str) -> Route{
    match(method, path){
                ("GET", "/") => Route::Home,
                ("GET", "/health") => Route::Health,
                ("GET", "/about") => Route::About,
                _ => Route::NotFound
            }
}

fn handle_client(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line)? == 0 {
        return Ok(());
    };
    let mut header = String::new();
    loop {
        header.clear();
        if reader.read_line(&mut header)? == 0 
            || header == "\r\n"
            || header == "\n"{
                break;
            }
        }
            let mut parts = req_line.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("");
            

            let (status, body) = match request_route(method, path){
                Route::Home => ("200 OK", "Hello from Rust Networking\n"),
                Route::Health => ("200 OK", "Your server is healthy and efficient\n"),
                Route::About => ("200 OK", "Miniserver built using Rust by Ahmed Osman"),
                Route::NotFound => ("400 NotFound", "Your request was not found\n")
            };

            let responce = format!(
                "HTTP/1.1 {status}\r\nContent-Type: text/plain;
                 charset=utf-8\r\n
                 Content-Length: {}\r\n
                 Connection: close\r\n
                 \r\n

                 Body: '{body}'", body.len());
            reader.get_mut().write_all(responce.as_bytes())?;
            reader.get_mut().flush()?;
            
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");
    let pool = ThreadPool::new(4); // fixed thread pool

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {

                pool.execute(move || {
                    if let Err(err) = handle_client(stream) {
                    eprintln!("Client error: {err}");
                    }
                });
                    
            }
            Err(err) => {
                eprintln!("Connection failed: {err}");
            }
        }
    }

    Ok(())
}