use std::error::Error;
use std::fs::File;
use std::net::Ipv6Addr;

// using Box<dyn Error> as the error of Result means that upstream error types are converted to the same type (error types lost)
// best not to use Box<dyn Error> for upstreaming errors

fn main() -> Result<(), Box<dyn Error>> {
    let f = File::open("notexits.txt")?;

    let localhost = "::1".parse::<Ipv6Addr>()?;

    Ok(())
}
