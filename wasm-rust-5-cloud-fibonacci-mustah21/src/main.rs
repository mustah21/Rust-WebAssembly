use fibonacci_api_lib::{process_request, ErrorResponse};
use std::io::{self, Read};

#[cfg(not(tarpaulin_include))]
fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    match process_request(&input) {
        Ok(response) => println!("{response}"),
        Err(error) => {
            let body = serde_json::to_string(&ErrorResponse { error }).unwrap_or_default();
            println!("{body}");
        }
    }
    Ok(())
}
