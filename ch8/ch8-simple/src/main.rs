use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let url = "https://example.com";
    let mut response = reqwest::get(url)?;

    let content = response.text()?;
    println!("{}", content);

    Ok(())
}
